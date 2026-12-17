# Fix the stack machine

This crate assembles a small stack-machine language and runs it. It is split
across `src/lib.rs`, `src/lexer.rs`, `src/asm.rs` and `src/vm.rs`. Users have
reported the bugs below. Find and fix them, wherever they are. Keep every
public name and signature.

**Bug reports**

1. "`PUSH 1` is rejected as an unknown instruction, but `push 1` works."
2. "`push -0x10` pushes 16 instead of -16."
3. "When my program has blank lines, assembly errors point at the wrong line."
4. "`push 7`, `push 3`, `sub` leaves -4 instead of 4."
5. "`mod` by zero reports `Overflow` instead of `DivideByZero`."
6. "Any program that uses `call` never finishes; it hits the step limit."
7. "A run limited to 2 steps can execute 3 instructions."

**How it is supposed to work**

- `tokenize_line` drops everything from `;` on and splits on whitespace. A
  first word ending in `:` is a label; the first other word is the
  instruction name, lower-cased. Later words that start with a digit (after an
  optional `-` or `+`) are numbers, decimal or `0x` hex, with the sign applied
  to either; anything else is a name. A malformed number is an error holding
  its text.
- `assemble` handles one instruction per line, with an optional label before
  it, or a label on a line of its own; a label names the next instruction.
  Instruction names: `push n`, `pop`, `dup`, `swap`, `over`, `add`, `sub`,
  `mul`, `div`, `mod`, `jmp/jz/jnz/call label`, `ret`, `load/store name`,
  `print`, `halt`. Errors give the 1-based line in the source, counting every
  line including blank ones and comments.
- `run` starts at instruction 0 and stops at `halt` or after the last
  instruction. Binary operations pop `b` then `a` and push `a op b`, using
  checked arithmetic (`Overflow` on overflow) and `DivideByZero` for `div` or
  `mod` by zero. `jz`/`jnz` pop a value and jump if it is zero / non-zero.
  `call` jumps and remembers the instruction after it; `ret` goes back there.
  `print` pops a value into `output`. Runtime errors carry the index of the
  failing instruction. At most `max_steps` instructions run; needing more is
  `StepLimit`. `steps` counts the instructions run.
