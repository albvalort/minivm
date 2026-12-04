//! Small language server for `.mvm` files. It only aligns text:
//! labels in column 0 and instructions in column `WIDTH`.

use serde_json::{json, Value};
use std::cmp::Ordering;
use std::collections::HashMap;
use std::io::{self, BufRead, Write};

/// Column where instructions start. Keep it equal to `tab_size` in
/// `languages/mvm/config.toml`.
const WIDTH: usize = 8;

/// If the line starts with a label, returns (label with its colon, the rest).
fn split_label(line: &str) -> Option<(&str, &str)> {
    let line = line.trim_start();
    let (name, _) = line.split_once(':')?;
    let mut chars = name.chars();
    let first = chars.next()?;
    let valid = (first.is_ascii_alphabetic() || first == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_');
    valid.then(|| line.split_at(name.len() + 1))
}

/// Spaces after a label to reach column `WIDTH` (one if the label is too long).
fn padding(label: &str) -> String {
    " ".repeat(WIDTH.saturating_sub(label.len()).max(1))
}

/// The whole line, aligned. Used by "format document".
fn format_line(line: &str) -> String {
    let text = line.trim();
    if text.is_empty() {
        return String::new();
    }
    if let Some((label, rest)) = split_label(text) {
        let rest = rest.trim();
        if rest.is_empty() {
            return label.to_string();
        }
        return format!("{label}{}{rest}", padding(label));
    }
    // A comment in column 0 stays there.
    if line.starts_with('#') {
        return text.to_string();
    }
    format!("{}{text}", " ".repeat(WIDTH))
}

fn edit(line: usize, start: usize, end: usize, text: &str) -> Value {
    json!({
        "range": {
            "start": { "line": line, "character": start },
            "end": { "line": line, "character": end },
        },
        "newText": text,
    })
}

fn format_document(text: &str) -> Vec<Value> {
    text.lines()
        .enumerate()
        .filter_map(|(row, line)| {
            let new = format_line(line);
            // LSP columns are UTF-16 units.
            (new != line).then(|| edit(row, 0, line.encode_utf16().count(), &new))
        })
        .collect()
}

/// Changes a run of spaces that starts at `start` from `old` to `new` columns.
fn resize(row: usize, start: usize, old: usize, new: usize) -> Option<Value> {
    match old.cmp(&new) {
        Ordering::Less => Some(edit(row, start, start, &" ".repeat(new - old))),
        Ordering::Greater => Some(edit(row, start, start + old - new, "")),
        Ordering::Equal => None,
    }
}

fn leading_spaces(text: &str) -> usize {
    text.len() - text.trim_start().len()
}

/// Edits after typing one character, with the cursor at `column`.
fn format_on_type(line: &str, row: usize, column: usize, typed: &str) -> Vec<Value> {
    // Labels are ASCII, so before the cursor bytes and columns are the same.
    let Some((before, after)) = line.split_at_checked(column) else {
        return vec![];
    };
    let indent = leading_spaces(before);
    let gap = leading_spaces(after);
    let mut edits = vec![];

    if typed != ":" && typed != " " {
        // First letter of a line: start writing in column `WIDTH`.
        if before.trim_start() == typed && gap == 0 && split_label(line).is_none() {
            edits.extend(resize(row, 0, indent, WIDTH));
        }
        return edits;
    }

    let Some((label, rest)) = split_label(before) else {
        return edits;
    };
    if !rest.trim().is_empty() {
        return edits;
    }
    let colon = indent + label.len();
    let width = padding(label).len();
    if typed == ":" && rest.is_empty() {
        edits.extend(resize(row, 0, indent, 0));
        // The line already had an instruction: move it to its column.
        if !after.trim().is_empty() {
            let start = if gap > width { column } else { column + gap };
            edits.extend(resize(row, start, gap, width));
        }
    } else if typed == " " && !rest.is_empty() {
        // Change the spaces before the cursor, so it ends in the column.
        edits.extend(resize(row, 0, indent, 0));
        edits.extend(resize(row, colon, rest.len(), width));
        edits.extend(resize(row, column, gap, 0));
    }
    edits
}

fn read_message(input: &mut impl BufRead) -> io::Result<Option<Value>> {
    let mut length = 0;
    loop {
        let mut header = String::new();
        if input.read_line(&mut header)? == 0 {
            return Ok(None);
        }
        let header = header.trim();
        if header.is_empty() {
            break;
        }
        if let Some((name, value)) = header.split_once(':') {
            if name.eq_ignore_ascii_case("content-length") {
                length = value.trim().parse().map_err(io::Error::other)?;
            }
        }
    }
    let mut body = vec![0; length];
    input.read_exact(&mut body)?;
    Ok(Some(serde_json::from_slice(&body)?))
}

fn main() -> io::Result<()> {
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    let mut documents: HashMap<String, String> = HashMap::new();

    while let Some(message) = read_message(&mut input)? {
        let params = &message["params"];
        let uri = params["textDocument"]["uri"].as_str().unwrap_or_default();
        let mut result = Value::Null;
        let mut known = true;

        match message["method"].as_str().unwrap_or_default() {
            "initialize" => {
                let mut triggers = vec![" ".to_string(), "_".to_string()];
                triggers.extend(('a'..='z').chain('A'..='Z').map(String::from));
                result = json!({
                    "capabilities": {
                        // 1 = the editor sends the full text on every change.
                        "textDocumentSync": { "openClose": true, "change": 1 },
                        "documentFormattingProvider": true,
                        "documentOnTypeFormattingProvider": {
                            "firstTriggerCharacter": ":",
                            "moreTriggerCharacter": triggers,
                        },
                    },
                    "serverInfo": { "name": "mvm-lsp" },
                });
            }
            "textDocument/didOpen" => {
                let text = params["textDocument"]["text"].as_str().unwrap_or_default();
                documents.insert(uri.to_string(), text.to_string());
            }
            "textDocument/didChange" => {
                let change = params["contentChanges"].as_array().and_then(|c| c.last());
                if let Some(text) = change.and_then(|c| c["text"].as_str()) {
                    documents.insert(uri.to_string(), text.to_string());
                }
            }
            "textDocument/didClose" => {
                documents.remove(uri);
            }
            "textDocument/formatting" => {
                if let Some(text) = documents.get(uri) {
                    result = format_document(text).into();
                }
            }
            "textDocument/onTypeFormatting" => {
                let row = params["position"]["line"].as_u64().unwrap_or(0) as usize;
                let column = params["position"]["character"].as_u64().unwrap_or(0) as usize;
                let typed = params["ch"].as_str().unwrap_or_default();
                if let Some(line) = documents.get(uri).and_then(|t| t.lines().nth(row)) {
                    result = format_on_type(line, row, column, typed).into();
                }
            }
            "shutdown" => {}
            "exit" => break,
            _ => known = false,
        }

        // Only requests have an id and a method, and only they need an answer.
        if let (Some(id), true) = (message.get("id"), message.get("method").is_some()) {
            let answer = if known {
                json!({ "jsonrpc": "2.0", "id": id, "result": result })
            } else {
                json!({ "jsonrpc": "2.0", "id": id,
                        "error": { "code": -32601, "message": "method not found" } })
            };
            let body = answer.to_string();
            write!(output, "Content-Length: {}\r\n\r\n{body}", body.len())?;
            output.flush()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_lines() {
        let pad = " ".repeat(WIDTH);
        assert_eq!(format_line("Push(3)"), format!("{pad}Push(3)"));
        assert_eq!(format_line("    loop:"), "loop:");
        assert_eq!(format_line("loop: Dup"), format!("loop:{}Dup", " ".repeat(WIDTH - 5)));
        assert_eq!(format_line("# note: hi"), "# note: hi");
        assert_eq!(format_line("  Dup # a: b"), format!("{pad}Dup # a: b"));
        assert_eq!(format_line("   "), "");
        assert_eq!(format_line("a_very_long_label_name:  Dup"), "a_very_long_label_name: Dup");
        let once = format_line("loop: Dup");
        assert_eq!(format_line(&once), once);
    }

    /// Types one character at `column` and returns the line after the edits.
    fn type_at(line: &str, column: usize, typed: &str) -> String {
        let mut text = line.to_string();
        text.insert_str(column, typed);
        let mut edits = format_on_type(&text, 0, column + 1, typed);
        let at = |e: &Value, side: &str| e["range"][side]["character"].as_u64().unwrap() as usize;
        edits.sort_by_key(|e| std::cmp::Reverse(at(e, "start")));
        for e in &edits {
            text.replace_range(at(e, "start")..at(e, "end"), e["newText"].as_str().unwrap());
        }
        text
    }

    #[test]
    fn formats_while_typing() {
        let pad = " ".repeat(WIDTH);
        let gap = " ".repeat(WIDTH - 5);
        let done = format!("loop:{gap}Dup");
        // New lines.
        assert_eq!(type_at("", 0, "P"), format!("{pad}P"));
        assert_eq!(type_at(&format!("{pad}loop"), WIDTH + 4, ":"), "loop:");
        assert_eq!(type_at("loop:", 5, " "), format!("loop:{gap}"));
        assert_eq!(type_at(&format!("loop:{gap}"), WIDTH, " "), format!("loop:{gap}"));
        // A label in a line that already has an instruction.
        for before in 0..=WIDTH {
            let line = format!("{}loop{}Dup", " ".repeat(before), " ".repeat(WIDTH - before));
            assert_eq!(type_at(&line, before + 4, ":"), done);
        }
        assert_eq!(type_at(&format!("loop{}Dup", " ".repeat(30)), 4, ":"), done);
        assert_eq!(type_at(&done, 5, " "), done);
        assert_eq!(type_at("loop:Dup", 5, " "), done);
        // Nothing to do.
        assert_eq!(type_at("oop: Dup", 0, "l"), "loop: Dup");
        assert_eq!(type_at("# hi:", 5, " "), "# hi: ");
        assert_eq!(type_at("Dup", 3, " "), "Dup ");
    }
}
