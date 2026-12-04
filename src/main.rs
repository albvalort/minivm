#[derive(Debug, Clone)]
enum Operations {
    Push(i64),
    Add,
    Sub,
    Mul,
    Print,
    Halt,
    Jump(usize),
    JumpIfZero(usize),
    Dup,
    Pop,
    Swap,
    Div,
    Mod,
    JumpIfNotZero(usize),
}

#[derive(Debug)]
enum VMError {
    _StackOverflow,
    StackUnderflow,
    InstructionNotFound(String),
    NotPushingANumber,
    InvalidJump,
    DivisionByZero,
    MaxStepsReached,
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
}

fn trim_value(input: &str) -> &str {
    let list: Vec<&str> = input.split(['(', ')']).collect();
    return list[1];
}

fn tokenize_instructions(input: &str, separator: char) -> Result<Vec<Operations>, VMError> {
    let mut tokens: Vec<Operations> = vec![];
    for word in input.split(separator) {
        let word_trimmed = word.trim();
        if word_trimmed.is_empty() {
            continue;
        }
        match word_trimmed {
            "Add" => tokens.push(Operations::Add),
            "Sub" => tokens.push(Operations::Sub),
            "Mul" => tokens.push(Operations::Mul),
            "Print" => tokens.push(Operations::Print),
            "Halt" => tokens.push(Operations::Halt),
            "Dup" => tokens.push(Operations::Dup),
            "Pop" => tokens.push(Operations::Pop),
            "Swap" => tokens.push(Operations::Swap),
            "Div" => tokens.push(Operations::Div),
            "Mod" => tokens.push(Operations::Mod),
            _ => {
                if word_trimmed.starts_with("Push") {
                    let number_stringed: &str = trim_value(word_trimmed);

                    match number_stringed.parse::<i64>() {
                        Ok(x) => tokens.push(Operations::Push(x)),
                        Err(_) => return Err(VMError::NotPushingANumber),
                    };
                } else if word_trimmed.starts_with("JumpIfZero") {
                    let number_stringed: &str = trim_value(word_trimmed);

                    match number_stringed.parse::<usize>() {
                        Ok(x) => tokens.push(Operations::JumpIfZero(x)),
                        Err(_) => return Err(VMError::NotPushingANumber),
                    };
                } else if word_trimmed.starts_with("JumpIfNotZero") {
                    let number_stringed: &str = trim_value(word_trimmed);

                    match number_stringed.parse::<usize>() {
                        Ok(x) => tokens.push(Operations::JumpIfNotZero(x)),
                        Err(_) => return Err(VMError::NotPushingANumber),
                    };
                } else if word_trimmed.starts_with("Jump") {
                    let number_stringed: &str = trim_value(word_trimmed);

                    match number_stringed.parse::<usize>() {
                        Ok(x) => tokens.push(Operations::Jump(x)),
                        Err(_) => return Err(VMError::NotPushingANumber),
                    };
                } else {
                    return Err(VMError::InstructionNotFound(word_trimmed.to_string()));
                }
            }
        }
    }

    return Ok(tokens);
}

fn main() {
    let file_content: String =
        match std::fs::read_to_string("test_programs/test_program_push_dup.mvm") {
            Ok(x) => x,
            Err(x) => panic!("{:?}", x),
        };

    let instructions = (file_content.as_str(), '\n');
    //let instructions = ("Push(2), Push(3), Add, Push(4), Mul, Print, Halt", ',');
    //let instructions = ("Push(5), Push(2), Sub, Print, Halt", ',');
    //let instructions = ("Push(3), Dup, JumpIfZero(8), Dup, Print, Push(1), Sub, Jump(1), Halt", ',');
    // /let instructions = ("Push(1), Push(2), Swap, Pop, Print, Halt", ',');
    // let instructions: (&str, char) = (
    //     "Push(3), Dup, Print, Push(1), Sub, Dup, JumpIfNotZero(1), Halt",
    //     ',',
    // );
    //let instructions = ("Push(3)\n Dup\n Print\n Push(1)\n Sub\n Dup\n JumpIfNotZero(1)\n Halt", '\n'); //\n
    let tokenized_instructions = match tokenize_instructions(instructions.0, instructions.1) {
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
    };

    println!("Start program counter: {:?}", vm._program_counter);
    let _ = vm.run(tokenized_instructions);
    println!("End program counter: {:?}", vm._program_counter);
    println!("Steps made {:?}", vm._step_number);
}
