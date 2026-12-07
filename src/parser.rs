use std::collections::HashMap;

use crate::Operations;
use crate::VMError;

fn trim_value(input: &str) -> &str {
    let list: Vec<&str> = input.split(['(', ')']).collect();
    return list[1];
}

fn resolve_target(arg: &str, label_map: &HashMap<&str, usize>) -> Result<usize, VMError> {
    if let Ok(x) = arg.parse::<usize>() {
        return Ok(x);
    }

    label_map
        .get(arg.trim())
        .copied()
        .ok_or_else(|| VMError::LabelNotFound(arg.to_string()))
}

fn get_token(
    input: (&str, usize),
    label_map: &HashMap<&str, usize>,
) -> Result<Operations, VMError> {
    let return_value = match input.0 {
        "Add" => Operations::Add,
        "Sub" => Operations::Sub,
        "Mul" => Operations::Mul,
        "Print" => Operations::Print,
        "Halt" => Operations::Halt,
        "Dup" => Operations::Dup,
        "Pop" => Operations::Pop,
        "Swap" => Operations::Swap,
        "Div" => Operations::Div,
        "Mod" => Operations::Mod,
        "Cmp" => Operations::Cmp,
        "Neg" => Operations::Neg,
        "Inc" => Operations::Inc,
        "Dec" => Operations::Dec,
        "Over" => Operations::Over,
        "Rot" => Operations::Rot,
        "Input" => Operations::Input,
        "And" => Operations::And,
        "Or" => Operations::Or,
        "Xor" => Operations::Xor,
        "Not" => Operations::Not,
        "Shl" => Operations::Shl,
        "Shr" => Operations::Shr,
        _ => {
            if input.0.starts_with("Push") {
                let number_stringed: &str = trim_value(input.0);

                match number_stringed.parse::<i64>() {
                    Ok(x) => Operations::Push(x),
                    Err(_) => return Err(VMError::NotPushingANumber),
                }
            } else if input.0.starts_with("JumpIfZero") {
                let target = resolve_target(trim_value(input.0), label_map)?;
                Operations::JumpIfZero(target)
            } else if input.0.starts_with("JumpIfNotZero") {
                let target = resolve_target(trim_value(input.0), label_map)?;
                Operations::JumpIfNotZero(target)
            } else if input.0.starts_with("JumpIfNeg") {
                let target = resolve_target(trim_value(input.0), label_map)?;
                Operations::JumpIfNeg(target)
            } else if input.0.starts_with("JumpIfNotNeg") {
                let target = resolve_target(trim_value(input.0), label_map)?;
                Operations::JumpIfNotNeg(target)
            } else if input.0.starts_with("JumpIfPos") {
                let target = resolve_target(trim_value(input.0), label_map)?;
                Operations::JumpIfPos(target)
            } else if input.0.starts_with("JumpIfNotPos") {
                let target = resolve_target(trim_value(input.0), label_map)?;
                Operations::JumpIfNotPos(target)
            } else if input.0.starts_with("Jump") {
                let target = resolve_target(trim_value(input.0), label_map)?;
                Operations::Jump(target)
            } else {
                return Err(VMError::InstructionNotFound(input.0.to_string()));
            }
        }
    };
    return Ok(return_value);
}

pub fn tokenize_instructions(
    input: Vec<&str>,
    labels_map: &HashMap<&str, usize>,
) -> Result<Vec<Operations>, VMError> {
    let mut tokens: Vec<Operations> = vec![];
    for (i, line) in input.iter().enumerate() {
        let line_trimmed = line.trim();
        if line_trimmed.starts_with('#') || line_trimmed.is_empty() {
            continue;
        }
        'word_separator: for word in line_trimmed.split_whitespace() {
            if word.starts_with('#') {
                break 'word_separator;
            }
            tokens.push(get_token((word, i), labels_map)?);
        }
    }

    return Ok(tokens);
}

pub fn clean_instructions(
    input: &str,
    separator: char,
) -> Result<(Vec<&str>, HashMap<&str, usize>), VMError> {
    let mut cleaned_instructions: Vec<&str> = vec![];
    let mut label_pairs: HashMap<&str, usize> = HashMap::new();
    let mut instruction_index: usize = 0;

    for line in input.split(separator) {
        let code = line.split('#').next().unwrap_or("").trim();

        if code.is_empty() {
            continue;
        }

        let instruction = match code.split_once(':') {
            Some((label, instruction)) => {
                label_pairs.insert(label.trim(), instruction_index);
                instruction.trim()
            }
            None => code,
        };

        instruction_index += instruction.split_whitespace().count();
        cleaned_instructions.push(instruction);
    }

    Ok((cleaned_instructions, label_pairs))
}
