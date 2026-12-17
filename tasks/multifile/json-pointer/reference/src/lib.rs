//! A small JSON library: values, a parser, JSON Pointer (RFC 6901) and a
//! subset of JSON Patch (RFC 6902).

mod parse;
mod patch;
mod pointer;
mod value;

pub use parse::{ParseError, parse};
pub use patch::{Op, PatchError, apply_patch};
pub use pointer::{Pointer, PointerError};
pub use value::Value;
