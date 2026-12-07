use crate::Operations;
use crate::VMError;

pub struct VM {
    pub _stack: Vec<i64>,
    pub _program_counter: usize,
    pub _halted: bool,
    pub _step_number: usize,
    pub _debug_print: bool,
    pub _step_limit: Option<usize>,
    pub _instructions: Vec<Operations>,
    pub _frame_stack: Vec<Frame>,
    pub _frame_window: usize,
}

pub struct Frame {
    pub return_adress: usize,
    pub locals: Vec<Option<i64>>,
}

pub fn new(
    debug_print: bool,
    step_limit: Option<usize>,
    instructions: Vec<Operations>,
    frame_window: usize,
) -> VM {
    let mut vm = VM {
        _debug_print: debug_print,
        _step_limit: step_limit,
        _instructions: instructions,
        _stack: vec![],
        _program_counter: 0,
        _halted: false,
        _step_number: 0,
        _frame_stack: vec![],
        _frame_window: frame_window,
    };

    vm._frame_stack.push(Frame {
        return_adress: 0,
        locals: vec![None; vm._frame_window],
    });

    return vm;
}

impl VM {
    pub fn run(&mut self) -> Result<i64, VMError> {
        while !self._halted {
            match self._instructions[self._program_counter] {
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
                Operations::Dec => self.stack_dec()?,
                Operations::Inc => self.stack_inc()?,
                Operations::Neg => self.stack_neg()?,
                Operations::Over => self.stack_over()?,
                Operations::Rot => self.stack_rot()?,
                Operations::Input => self.stack_input()?,
                Operations::And => self.stack_and()?,
                Operations::Or => self.stack_or()?,
                Operations::Xor => self.stack_xor()?,
                Operations::Not => self.stack_not()?,
                Operations::Shl => self.stack_shl()?,
                Operations::Shr => self.stack_shr()?,
            }
            self._program_counter += 1;
            self._step_number += 1;
            if self._debug_print {
                println!("{:?}", self._stack)
            }

            if let Some(x) = self._step_limit
                && self._step_number > x
            {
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
        if destination >= self._instructions.len() {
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

    fn stack_dec(&mut self) -> Result<(), VMError> {
        let value_1 = self._stack.pop().ok_or(VMError::StackUnderflow)? - 1;
        self._stack.push(value_1);
        Ok(())
    }

    fn stack_inc(&mut self) -> Result<(), VMError> {
        let value_1 = self._stack.pop().ok_or(VMError::StackUnderflow)? + 1;
        self._stack.push(value_1);
        Ok(())
    }

    fn stack_neg(&mut self) -> Result<(), VMError> {
        let value_1 = -1 * self._stack.pop().ok_or(VMError::StackUnderflow)?;
        self._stack.push(value_1);
        Ok(())
    }

    fn stack_over(&mut self) -> Result<(), VMError> {
        let value_1 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        let value_2 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        self._stack.push(value_2);
        self._stack.push(value_1);
        self._stack.push(value_2);
        Ok(())
    }

    fn stack_rot(&mut self) -> Result<(), VMError> {
        let value_1 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        let value_2 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        let value_3 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        self._stack.push(value_2);
        self._stack.push(value_1);
        self._stack.push(value_3);
        Ok(())
    }

    fn stack_input(&mut self) -> Result<(), VMError> {
        let mut s: String = String::new();
        let _ = std::io::stdin()
            .read_line(&mut s)
            .map_err(|e| VMError::InputFailed(e.to_string()))?;
        self._stack.push(
            s.trim()
                .parse::<i64>()
                .map_err(|_| VMError::NotPushingANumber)?, //TODO: Create new error
        );
        Ok(())
    }

    fn stack_and(&mut self) -> Result<(), VMError> {
        let value_1 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        let value_2 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        self._stack.push(value_1 & value_2);
        Ok(())
    }

    fn stack_or(&mut self) -> Result<(), VMError> {
        let value_1 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        let value_2 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        self._stack.push(value_1 | value_2);
        Ok(())
    }

    fn stack_xor(&mut self) -> Result<(), VMError> {
        let value_1 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        let value_2 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        self._stack.push(value_1 ^ value_2);
        Ok(())
    }

    fn stack_not(&mut self) -> Result<(), VMError> {
        let value_1 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        self._stack.push(!value_1);
        Ok(())
    }
    fn stack_shl(&mut self) -> Result<(), VMError> {
        let value_1 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        let value_2 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        self._stack.push(value_2 << value_1);
        Ok(())
    }

    fn stack_shr(&mut self) -> Result<(), VMError> {
        let value_1 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        let value_2 = self._stack.pop().ok_or(VMError::StackUnderflow)?;
        self._stack.push(value_2 >> value_1);
        Ok(())
    }

    fn stack_frame_new(&mut self, return_address: usize) -> Result<(), VMError> {
        self._frame_stack.push(Frame {
            return_adress: return_address + 1, // Logic of jump
            locals: vec![None; self._frame_window],
        });
        Ok(())
    }
}
