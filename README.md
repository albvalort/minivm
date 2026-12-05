# minivm
 
A small stack-based virtual machine written in Rust. It is a learning project.
 
The long-term goal is to grow it, step by step, into a small **JVM-like machine**: typed values, a heap with objects, method calls, a binary bytecode format with a class-file-like header, and a verifier.
 
A program is a list of instructions. The VM runs them one by one and uses a stack to hold numbers.
 
## Instructions
 
| Instruction        | What it does                                                        |
|--------------------|----------------------------------------------------------------------|
| `Push(n)`          | Put the number `n` on the stack                                     |
| `Pop`              | Drop the top of the stack                                           |
| `Dup`              | Copy the top of the stack                                           |
| `Swap`             | Swap the top two numbers                                            |
| `Add`              | Pop two numbers and push their sum                                  |
| `Sub`              | Pop two numbers and push the second minus the top                   |
| `Mul`              | Pop two numbers and push their product                              |
| `Div`              | Pop two numbers and push the second divided by the top               |
| `Mod`              | Pop two numbers and push the remainder of second / top               |
| `Cmp`              | Pop two numbers and push 1 (second > top), 0 (equal) or -1 (less)    |
| `Print`            | Pop the top and print it                                            |
| `Jump(t)`          | Go to target `t`                                                     |
| `JumpIfZero(t)`    | Pop the top. If it is 0, go to `t`                                   |
| `JumpIfNotZero(t)` | Pop the top. If it is not 0, go to `t`                               |
| `JumpIfNeg(t)`     | Pop the top. If it is < 0, go to `t`                                 |
| `JumpIfNotNeg(t)`  | Pop the top. If it is >= 0, go to `t`                                |
| `JumpIfPos(t)`     | Pop the top. If it is > 0, go to `t`                                 |
| `JumpIfNotPos(t)`  | Pop the top. If it is <= 0, go to `t`                                |
| `Halt`             | Stop the program                                                    |
 
A jump target `t` is either an instruction number (counted from 0) or a label.
 
## Program format
 
A program is a text file (`.mvm`), one instruction per line.
 
- Everything after `#` is a comment.
- A label is a name followed by `:`, and it points to the instruction that follows it (on the same line or the next one).
- Blank lines are ignored.
 
Example: count down from 3.
 
```
# count down from 3 to 1
        Push(3)
loop:   Dup
        Print
        Push(1)
        Sub
        Dup
        JumpIfNotZero(loop)   # keep looping while it is not 0
        Halt
```
 
Output:
 
```
3
2
1
```
 
More examples are in `test_programs/`.
 
## Run
 
```
cargo run
```
 
The program to run is still hard-coded in `main()`(`test_programs/<name>.mvm`). Reading it from the command line is the first item of the roadmap.
 
## Errors
 
- `StackUnderflow`: an instruction needs a number but the stack is empty.
- `InstructionNotFound`: the program has an unknown instruction.
- `NotPushingANumber`: the argument of `Push` is not a valid number.
- `InvalidJump`: a jump goes outside the program.
- `DivisionByZero`: `Div` or `Mod` with a zero divisor.
- `MaxStepsReached`: the program ran more steps than the step limit (stops infinite loops).
- `LabelNotFound`: a jump uses a label that does not exist.
 
## Done
 
- [x] `Pop`, `Swap`
- [x] Comments in programs (everything after `#`)
- [x] `Div` and `Mod`, with a `DivisionByZero` error
- [x] `JumpIfNotZero(n)`
- [x] Programs on many lines, one instruction per line
- [x] Sign jumps: `JumpIfNeg`, `JumpIfNotNeg`, `JumpIfPos`, `JumpIfNotPos`
- [x] `Cmp` (like `lcmp` in the JVM)
- [x] Step limit
- [x] Labels (`loop:`) instead of instruction numbers
- [x] Syntax highlighting: tree-sitter grammar and a Zed extension
 
## Roadmap to a JVM
 
Each phase builds on the previous one. Do not skip ahead: the later phases only make sense with a solid base.
 
### Phase 0: Cleanup (before adding features)
 
Small fixes found while reading the code. They make the next phases safer.
 
- [ ] Running past the last instruction without `Halt` panics. Return an error (`PcOutOfRange`) or treat it as an implicit `Halt`
- [ ] Jumping to 0 underflows (`destination - 1` with `usize`). Jump by setting the program counter directly and skip the increment, instead of the`- 1` trick
- [ ] The jump check should be `destination >= len`, not `>`
- [ ] Checked arithmetic (`checked_add`, `checked_mul`...) with an`Overflow` error instead of a panic
- [ ] Do not ignore the result of `vm.run`: print the error and exit with a non-zero code
- [ ] Merge the seven jump functions into one helper that takes a condition
- [ ] Remove unused fields (`_result`, `_label_list`, the duplicated`_instructions`)
- [ ] Separate the code into modules: `parser`, `vm`, `error`
- [ ] Keep README, examples and the grammar in sync (the tree-sitter example`labels.mvm` uses `Dec` and commas, which do not exist yet)
 
### Phase 1: A usable VM
 
- [ ] Read the program from a file given on the command line
- [ ] `Neg`, `Inc` and `Dec`
- [ ] `Over` and `Rot`
- [ ] `And`, `Or`, `Not` (and maybe `Xor`, `Shl`, `Shr`)
- [ ] Stack size limit, with a `StackOverflow` error
- [ ] Trace mode: print the stack at every step (replace the `_debug_print`flag with a CLI option like `--trace`)
- [ ] `Input`: read a number from the keyboard
- [ ] Example programs: factorial, fibonacci, primes
- [ ] Automatic tests for the example programs (expected output next to each`.mvm`)
 
### Phase 2: Locals and functions
 
This is the first big step towards the JVM execution model: each call has its own frame.
 
- [ ] Local variables: `Store(n)` and `Load(n)`
- [ ] Call stack made of frames (return address + locals)
- [ ] `Call(label)` and `Ret`
- [ ] Function arguments and return value passed through the stack, like`invokestatic`
- [ ] Function labels with a declared number of arguments and locals (`fn add(2, 0):`)
- [ ] Call depth limit (`StackOverflow` for runaway recursion)
- [ ] Example programs: recursive factorial, recursive fibonacci
 
### Phase 3: Typed values
 
The JVM does not push "numbers": it pushes `int`, `long`, `float`, references... and the verifier checks them.
 
- [ ] A `Value` enum (`Int`, `Long`, `Bool`, `Null`) instead of `i64`everywhere
- [ ] Typed instructions or runtime type checks with a `TypeMismatch` error
- [ ] `Cmp` for each type, and conditional jumps that compare two values (`IfEq`, `IfLt`...)
- [ ] Constants: a constant pool and `Ldc(index)` to load a constant
 
### Phase 4: Heap, strings and objects
 
- [ ] Heap memory: `Alloc`, `LoadMem`, `StoreMem`
- [ ] Heap references as a `Ref` value (an index into the heap, not a raw pointer)
- [ ] Arrays: `NewArray`, `ArrayLoad`, `ArrayStore`, `ArrayLength`, with bounds checks
- [ ] Strings and `PrintStr`
- [ ] Objects: a class table with fields, `New`, `GetField` and `PutField`
- [ ] `Null` and a `NullPointer` error
- [ ] Garbage collector: start with mark and sweep
 
### Phase 5: Classes and methods
 
- [ ] Class definitions with fields and methods in the text format
- [ ] Method lookup by name and descriptor
- [ ] `InvokeStatic`, `InvokeSpecial` (constructors) and `InvokeVirtual`(dynamic dispatch)
- [ ] Inheritance and a vtable
- [ ] `This` and method arguments in the local variables
- [ ] Exceptions: `Throw`, handler tables (`try`/`catch` ranges) and stack unwinding
 
### Phase 6: Binary format and tooling
 
- [ ] Binary bytecode: encoder and decoder (one byte per opcode, operands after it)
- [ ] File header (magic number and version), like the `0xCAFEBABE` of class files
- [ ] Constant pool serialized in the file
- [ ] Disassembler (binary to text)
- [ ] Verifier: check stack depth, types and jump targets before running
- [ ] Interactive REPL
- [ ] Step-by-step debugger
- [ ] Native functions: `CallNative(n)` (printing, time, random...)
 
### Phase 7: Towards the real JVM
 
- [ ] Read a real `.class` file (header, constant pool, fields and methods)
- [ ] Map the JVM opcodes to the minivm ones (`iload`, `istore`, `iadd`,`invokestatic`...)
- [ ] Run a very simple Java program compiled with `javac`
- [ ] Minimal standard library through native methods (`System.out.println`,`String`)
- [ ] Threads and monitors (only at the very end)
 
