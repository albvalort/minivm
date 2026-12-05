mod error;
mod operations;
mod parser;
mod vm;

use error::VMError;
use operations::Operations;
use parser::{clean_instructions, tokenize_instructions};
use vm::VM;

fn main() {
    let test_file = "test_program_push_dup.mvm";
    let file_content: String = match std::fs::read_to_string(format!("test_programs/{test_file}")) {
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
        _debug_print: false,
        _step_limit: 9999,
        _instructions: tokenized_instructions,
    };

    println!("Start program counter: {:?}", vm._program_counter);
    let _ = vm.run();
    println!("End program counter: {:?}", vm._program_counter);
    println!("Steps made {:?}", vm._step_number);
}
