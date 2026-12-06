use std::fmt;

#[derive(Debug)]
pub enum VMError {
    StackUnderflow,
    InstructionNotFound(String),
    NotPushingANumber,
    InvalidJump,
    DivisionByZero,
    MaxStepsReached,
    LabelNotFound(String),
    InputFailed(String),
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
            VMError::InputFailed(s) => write!(f, "input failed: {s}"), // _ => write!(f, "{self:?}"),
        }
    }
}
