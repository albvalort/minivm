/// <reference types="tree-sitter-cli/dsl" />
// @ts-check

// Grammar for the minivm bytecode language (.mvm files).
// Instructions can be separated by commas or by new lines, like in the
// minivm tokenizer. Opcodes that are not implemented yet (Call, Store,
// Load...) are already here, so the colors keep working when they arrive.

module.exports = grammar({
  name: "mvm",

  // Lets `Jump` and `JumpIfZero` be keywords without breaking identifiers.
  word: ($) => $.identifier,

  // Spaces and new lines can go anywhere, and so can comments.
  extras: ($) => [/\s/, $.comment],

  rules: {
    source_file: ($) =>
      repeat(choice($.label_definition, $.instruction, $._separator)),

    _separator: (_) => ",",

    instruction: ($) => choice($.simple_instruction, $.instruction_with_argument),

    simple_instruction: ($) =>
      choice($.stack_op, $.arith_op, $.logic_op, $.io_op, $.control_op),

    instruction_with_argument: ($) =>
      seq(
        field("opcode", choice($.data_opcode, $.jump_opcode)),
        "(",
        field("argument", $.argument),
        ")",
      ),

    // Stack manipulation: no argument.
    stack_op: (_) => choice("Pop", "Dup", "Swap", "Over", "Rot"),

    // Math on the top of the stack.
    arith_op: (_) =>
      choice("Add", "Sub", "Mul", "Div", "Mod", "Neg", "Inc", "Dec"),

    // Comparisons and boolean logic.
    logic_op: (_) => choice("Eq", "Lt", "Gt", "And", "Or", "Not"),

    // Input and output.
    io_op: (_) => choice("Print", "PrintStr", "Input"),

    // Control flow with no argument.
    control_op: (_) => choice("Halt", "Ret"),

    // Opcodes that move data: `Push(3)`, `Store(0)`, `Load(0)`.
    data_opcode: (_) => choice("Push", "Store", "Load"),

    // Opcodes that move the program counter: `Jump(4)`, `Call(loop)`.
    jump_opcode: (_) =>
      choice("Jump", "JumpIfZero", "JumpIfNotZero", "Call", "CallNative"),

    // A number, or a label name.
    argument: ($) => choice($.number, $.identifier),

    // `loop:`
    label_definition: ($) => seq(field("name", $.identifier), ":"),

    number: (_) => /-?\d+/,

    identifier: (_) => /[A-Za-z_][A-Za-z0-9_]*/,

    // `# this is a comment`
    comment: (_) => token(seq("#", /[^\n]*/)),
  },
});
