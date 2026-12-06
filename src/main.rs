mod error;
mod operations;
mod parser;
mod vm;

use clap::Parser;
use error::VMError;
use operations::Operations;
use parser::{clean_instructions, tokenize_instructions};
use vm::VM;

/// A small stack based virtual machine
#[derive(Parser)]
#[command(version)]
struct CLI {
    /// Path of the program to run
    program: String,

    /// Print stack step by step
    #[arg(long)]
    trace: bool,

    /// Maximum number of steps
    #[arg(long)]
    max_steps: Option<usize>,
}

fn main() {
    let cli = CLI::parse();

    let file_content: String = match std::fs::read_to_string(cli.program) {
        Ok(x) => x,
        Err(x) => panic!("{:?}", x),
    };

    let instructions = (file_content.as_str(), '\n');

    let (cleaned_instructions, labels_map) =
        match clean_instructions(instructions.0, instructions.1) {
            Ok(value) => value,
            Err(error) => panic!("{:?}", error),
        };

    let tokenized_instructions = match tokenize_instructions(cleaned_instructions, &labels_map) {
        Ok(value) => value,
        Err(error) => panic!("{:?}", error),
    };

    println!("{:?}", tokenized_instructions);

    let mut vm = VM {
        _stack: vec![],
        _program_counter: 0,
        _halted: false,
        _step_number: 0,
        _debug_print: cli.trace,
        _step_limit: cli.max_steps,
        _instructions: tokenized_instructions,
    };

    println!("Start program counter: {:?}", vm._program_counter);
    if let Err(e) = vm.run() {
        eprintln!("error: {e}");
    }
    println!("End program counter: {:?}", vm._program_counter);
    println!("Steps made {:?}", vm._step_number);
}
