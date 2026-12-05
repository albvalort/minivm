# minivm
 
A small stack-based virtual machine written in Rust. It is a learning project.
 
A program is a list of instructions. The VM runs them one by one and uses a stack to hold numbers.
 
## Instructions
 
| Instruction    | What it does                                      |
|----------------|---------------------------------------------------|
| `Push(n)`      | Put the number `n` on the stack                   |
| `Dup`          | Copy the top of the stack                         |
| `Add`          | Pop two numbers and push their sum                |
| `Sub`          | Pop two numbers and push the second minus the top |
| `Mul`          | Pop two numbers and push their product            |
| `Print`        | Pop the top and print it                          |
| `Jump(n)`      | Go to instruction number `n`                      |
| `JumpIfZero(n)`| Pop the top. If it is 0, go to instruction `n`    |
| `Halt`         | Stop the program                                  |
 
Instructions are numbered from 0.
 
## Example
 
A program is one line of text, with instructions separated by commas.
This one counts down from 3:
 
```
Push(3), Dup, JumpIfZero(8), Dup, Print, Push(1), Sub, Jump(1), Halt
```
 
Output:
 
```
3
2
1
```
 
## Run
 
```
cargo run
```
 
The program to run is set in `main.rs`.
 
## Errors
 
- `StackUnderflow`: an instruction needs a number but the stack is empty.
- `InstructionNotFound`: the program has an unknown instruction.
- `NotPushingANumber`: the argument of an instruction is not a valid number.
- `InvalidJump`: a jump goes outside the program.
 
## TODO
 
- [x] `Pop`: drop the top of the stack
- [x] `Swap`: swap the top two numbers
- [x] Comments in programs (everything after `#`)
- [x] `Div` and `Mod`, with a `DivisionByZero` error
- [x] `JumpIfNotZero(n)`
- [x] Programs on many lines, one instruction per line
- [x] Sign jumps: `JumpIfNeg(n)`, `JumpIfNotNeg(n)`, `JumpIfPos(n)`, `JumpIfNotPos(n)`
- [x] `Cmp`: pop two numbers and push -1, 0 or 1 (like `lcmp` in the JVM)
- [x] Step limit, to stop infinite loops
- [x] Labels (`loop:`) instead of instruction numbers
- [ ] `Neg`, `Inc` and `Dec`
- [ ] Read the program from a file
- [ ] Local variables: `Store(n)` and `Load(n)`
- [ ] `Over` and `Rot`
- [ ] Stack size limit
- [ ] `And`, `Or` and `Not`
- [ ] Functions: `Call(n)` and `Ret`
- [ ] Trace mode: print the stack at every step
- [ ] `Input`: read a number from the keyboard
- [ ] Example programs: factorial, fibonacci, primes
- [ ] Automatic tests for the example programs
- [ ] Typed values (`Int`, `Bool`, ...) instead of only numbers
- [ ] Heap memory: `Alloc`, `LoadMem`, `StoreMem`
- [ ] Strings and `PrintStr`
- [ ] Binary bytecode: encoder and decoder
- [ ] Bytecode file header (magic number and version)
- [ ] Disassembler
- [ ] Interactive REPL
- [ ] Native functions: `CallNative(n)`
- [ ] Step-by-step debugger
