use std::{collections::HashMap, fmt};

#[derive(Debug, Clone)]
enum Operations {
    Push(i64),
    Add,
    Sub,
    Mul,
    Print,
    Halt,
    Dup,
    Pop,
    Swap,
    Div,
    Mod,
    Jump(usize),
    JumpIfZero(usize),
    JumpIfNotZero(usize),
    JumpIfNeg(usize),
    JumpIfNotNeg(usize),
    JumpIfPos(usize),
    JumpIfNotPos(usize),
    Cmp,
}

#[derive(Debug)]
enum VMError {
    StackUnderflow,
    InstructionNotFound(String),
    NotPushingANumber,
    InvalidJump,
    DivisionByZero,
    MaxStepsReached,
    LabelNotFound(String),
}

impl fmt::Display for VMError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            VMError::InstructionNotFound(s) => write!(f, "unknown instruction: {s}"),
            VMError::LabelNotFound(s) => write!(f, "label not found: {s}"),
            VMError::StackUnderflow => write!(f, "stack underflow"),
            VMError::NotPushingANumber => write!(f, "not pushing a number nor label"),
            VMError::InvalidJump => write!(f, "invalid jump"),
            VMError::DivisionByZero => write!(f, "division by zero"),
            VMError::MaxStepsReached => write!(f, "max steps of the vm"),
            // _ => write!(f, "{self:?}"),
        }
    }
}

struct VM {
    _stack: Vec<i64>,
    _program_counter: usize,
    _result: i64,
    _halted: bool,
    _step_number: usize,
    _instructions: Vec<Operations>,
    _debug_print: bool,
    _step_limit: usize,
    _label_list: Vec<usize>,
}

impl VM {
    fn run(&mut self, program: Vec<Operations>) -> Result<i64, VMError> {
        while !self._halted {
            match program[self._program_counter] {
                Operations::Push(value) => self.stack_push(value)?,
                Operations::Add => self.stack_add()?,
                Operations::Sub => self.stack_sub()?,
                Operations::Mul => self.stack_mul()?,
                Operations::Print => {
                    println!("{:?}", self.stack_print()?);
                }
                Operations::Halt => self.stack_halt()?,
                Operations::Jump(dst) => self.stack_jump(dst)?,
                Operations::JumpIfZero(dst) => self.stack_jump_if_zero(dst)?,
                Operations::Dup => self.stack_dup()?,
                Operations::Pop => self.stack_pop()?,
                Operations::Swap => self.stack_swap()?,
                Operations::Div => self.stack_div()?,
                Operations::Mod => self.stack_mod()?,
                Operations::JumpIfNotZero(dst) => self.stack_jump_if_not_zero(dst)?,
                Operations::JumpIfNeg(dst) => self.stack_jump_if_neg(dst)?,
                Operations::JumpIfNotNeg(dst) => self.stack_jump_if_not_neg(dst)?,
                Operations::JumpIfPos(dst) => self.stack_jump_if_pos(dst)?,
                Operations::JumpIfNotPos(dst) => self.stack_jump_if_not_pos(dst)?,
                Operations::Cmp => self.stack_cmp()?,
            }
            self._program_counter += 1;
            self._step_number += 1;
            if self._debug_print {
                println!("{:?}", self._stack)
            }
            if self._step_number > self._step_limit {
                return Err(VMError::MaxStepsReached);
            }
        }
        Ok(0)
    }

    fn stack_push(&mut self, input: i64) -> Result<(), VMError> {
        self._stack.push(input);
        Ok(())
    }

    fn stack_add(&mut self) -> Result<(), VMError> {
        let value_1 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        let value_2 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        self._stack.push(value_1 + value_2);
        Ok(())
    }

    fn stack_sub(&mut self) -> Result<(), VMError> {
        let value_1 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        let value_2 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        self._stack.push(value_2 - value_1);
        Ok(())
    }

    fn stack_mul(&mut self) -> Result<(), VMError> {
        let value_1 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        let value_2 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        self._stack.push(value_1 * value_2);
        Ok(())
    }

    fn stack_print(&mut self) -> Result<i64, VMError> {
        self._stack.pop().ok_or(VMError::StackUnderflow)
    }

    fn stack_halt(&mut self) -> Result<(), VMError> {
        self._halted = true;
        Ok(())
    }

    fn stack_jump(&mut self, destination: usize) -> Result<(), VMError> {
        if destination > self._instructions.len() {
            return Err(VMError::InvalidJump);
        }
        self._program_counter = destination - 1;
        Ok(())
    }

    fn stack_jump_if_zero(&mut self, destination: usize) -> Result<(), VMError> {
        let value_1 = self._stack.pop().ok_or(VMError::StackUnderflow)?;

        if value_1 != 0 {
            return Ok(());
        }

        if destination > self._instructions.len() {
            return Err(VMError::InvalidJump);
        }

        self._program_counter = destination - 1;
        Ok(())
    }

    fn stack_jump_if_not_zero(&mut self, destination: usize) -> Result<(), VMError> {
        let value_1 = self._stack.pop().ok_or(VMError::StackUnderflow)?;

        if value_1 == 0 {
            return Ok(());
        }

        if destination > self._instructions.len() {
            return Err(VMError::InvalidJump);
        }

        self._program_counter = destination - 1;
        Ok(())
    }

    fn stack_jump_if_neg(&mut self, destination: usize) -> Result<(), VMError> {
        let value_1 = self._stack.pop().ok_or(VMError::StackUnderflow)?;

        if value_1 >= 0 {
            return Ok(());
        }

        if destination > self._instructions.len() {
            return Err(VMError::InvalidJump);
        }

        self._program_counter = destination - 1;
        Ok(())
    }

    fn stack_jump_if_not_neg(&mut self, destination: usize) -> Result<(), VMError> {
        let value_1 = self._stack.pop().ok_or(VMError::StackUnderflow)?;

        if value_1 < 0 {
            return Ok(());
        }

        if destination > self._instructions.len() {
            return Err(VMError::InvalidJump);
        }

        self._program_counter = destination - 1;
        Ok(())
    }

    fn stack_jump_if_pos(&mut self, destination: usize) -> Result<(), VMError> {
        let value_1 = self._stack.pop().ok_or(VMError::StackUnderflow)?;

        if value_1 <= 0 {
            return Ok(());
        }

        if destination > self._instructions.len() {
            return Err(VMError::InvalidJump);
        }

        self._program_counter = destination - 1;
        Ok(())
    }

    fn stack_jump_if_not_pos(&mut self, destination: usize) -> Result<(), VMError> {
        let value_1 = self._stack.pop().ok_or(VMError::StackUnderflow)?;

        if value_1 > 0 {
            return Ok(());
        }

        if destination > self._instructions.len() {
            return Err(VMError::InvalidJump);
        }

        self._program_counter = destination - 1;
        Ok(())
    }

    fn stack_dup(&mut self) -> Result<(), VMError> {
        let value_1 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        self._stack.push(value_1);
        self._stack.push(value_1);
        Ok(())
    }

    fn stack_pop(&mut self) -> Result<(), VMError> {
        let _ = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        Ok(())
    }

    fn stack_swap(&mut self) -> Result<(), VMError> {
        let value_1 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        let value_2 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        self._stack.push(value_1);
        self._stack.push(value_2);
        Ok(())
    }

    fn stack_div(&mut self) -> Result<(), VMError> {
        let value_1 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        let value_2 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        if value_1 == 0 {
            return Err(VMError::DivisionByZero);
        }
        self._stack.push(value_2 / value_1);
        Ok(())
    }
    fn stack_mod(&mut self) -> Result<(), VMError> {
        let value_1 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        let value_2 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        if value_1 == 0 {
            return Err(VMError::DivisionByZero);
        }
        self._stack.push(value_2 % value_1);
        Ok(())
    }
    fn stack_cmp(&mut self) -> Result<(), VMError> {
        let value_1 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        let value_2 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        if value_2 > value_1 {
            self._stack.push(1);
        } else if value_2 == value_1 {
            self._stack.push(0);
        } else {
            self._stack.push(-1);
        }

        Ok(())
    }
}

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

fn tokenize_instructions(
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

fn clean_instructions(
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

fn main() {
    let test_file = "test_program_signjumps_2.mvm";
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
        _result: 1,
        _halted: false,
        _step_number: 0,
        _instructions: tokenized_instructions.clone(),
        _debug_print: false,
        _step_limit: 9999,
        _label_list: vec![],
    };

    println!("Start program counter: {:?}", vm._program_counter);
    let _ = vm.run(tokenized_instructions);
    println!("End program counter: {:?}", vm._program_counter);
    println!("Steps made {:?}", vm._step_number);
}
