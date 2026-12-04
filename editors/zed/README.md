# MVM for Zed

Colors and alignment for `.mvm` files in Zed. Works on Linux and macOS.

## Install

You need Rust (`cargo`). From the root of the repo:

```
./editors/zed/install.sh
```

Then quit Zed completely and open it again. The script links this folder into
Zed, so do not move the repo. If you move it, run the script again.

## What is here

- `languages/mvm/`: colors and indentation.
- `lsp/`: small language server. Labels go in column 0 and instructions in
  column 8, while you type and when you save.
- `src/`: tells Zed how to start the language server.
- `extension.wasm`, `grammars/mvm.wasm`: compiled files, the same for every system.
- `../tree-sitter-mvm/`: the grammar.

## Changes

- **Width:** edit `WIDTH` in `lsp/src/main.rs` and `tab_size` in
  `languages/mvm/config.toml`, then run `install.sh`.
- **Colors:** edit `languages/mvm/highlights.scm` and restart Zed.
- **Grammar** (needs the `tree-sitter` CLI), from `editors/tree-sitter-mvm`:

  ```
  tree-sitter generate
  tree-sitter build --wasm -o ../zed/grammars/mvm.wasm .
  ```

- **`src/lib.rs`** (needs `rustup target add wasm32-wasip2`), from `editors/zed`:

  ```
  cargo build --release --target wasm32-wasip2
  cp target/wasm32-wasip2/release/zed_mvm.wasm extension.wasm
  ```
