#[derive(Debug)]
enum Operations {
    Push(i64),
    Add,
    Sub,
    Mul,
    Print,
    Halt,
    Jump(usize),
    JumpIfZero(usize),
}

#[derive(Debug)]
enum VMError {
    _StackOverflow,
    StackUnderflow,
    InstructionNotFound,
}

struct VM {
    _stack: Vec<i64>,
    _program_counter: usize,
    _result: i64,
    _halted: bool,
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
                Operations::Jump(dst) => self.stack_jump(dst),
                Operations::JumpIfZero(dst) => self.stack_jump_if_zero(dst),
            }
            self._program_counter += 1;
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
}

fn trim_value(input: &str) -> {}

fn tokenize_instructions(input: &str) -> Result<Vec<Operations>, VMError> {
    let mut tokens: Vec<Operations> = vec![];
    for word in input.split(',') {
        let word_trimmed = word.trim();
        match word_trimmed {
            "Add" => tokens.push(Operations::Add),
            "Sub" => tokens.push(Operations::Sub),
            "Mul" => tokens.push(Operations::Mul),
            "Print" => tokens.push(Operations::Print),
            "Halt" => tokens.push(Operations::Halt),
            _ => {
                if word_trimmed.starts_with("Push(") {
                    let number: Vec<&str> = word.split(['(', ')']).collect();

                    match number[1].parse::<i64>() {
                        Ok(x) => tokens.push(Operations::Push(x)),
                        Err(_) => return Err(VMError::InstructionNotFound),
                    };
                }
            }
        }
    }

    return Ok(tokens);
}

fn main() {
    let mut vm = VM {
        _stack: vec![],
        _program_counter: 0,
        _result: 1,
        _halted: false,
    };

    //let instructions = "Push(2), Push(3), Add, Push(4), Mul, Print, Halt";
    let instructions = "Push(5), Push(2), Sub, Print, Halt";

    let tokenized_instructions = match tokenize_instructions(instructions) {
        Ok(value) => value,
        Err(error) => panic!("{:?}", error),
    };
    println!("{:?}", tokenized_instructions);
    println!("Start program counter: {:?}", vm._program_counter);
    let _ = vm.run(tokenized_instructions);
    println!("End program counter: {:?}", vm._program_counter);
}
