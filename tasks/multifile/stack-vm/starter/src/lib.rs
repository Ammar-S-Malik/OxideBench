//! A tiny stack machine: assemble text into a program, then run it.

mod asm;
mod lexer;
mod vm;

pub use asm::{AsmError, AsmErrorKind, Instr, Program, assemble};
pub use lexer::{Token, tokenize_line};
pub use vm::{Machine, VmError, run};
