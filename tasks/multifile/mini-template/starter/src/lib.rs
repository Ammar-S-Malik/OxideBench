//! A small text template engine: `{{ expr | filter }}`, `{% if %}`,
//! `{% for %}` and `{# comments #}`.

mod lexer;
mod parser;
mod render;
mod value;

pub use lexer::{Piece, lex};
pub use parser::{Filter, Node, parse};
pub use render::{Context, render};
pub use value::Value;

/// Everything that can go wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A `{{`, `{%` or `{#` without its closing pair; holds the byte offset
    /// of the opening.
    Unclosed(usize),
    /// A tag that isn't understood, as written (trimmed).
    BadTag(String),
    /// `{% else %}` or `{% end %}` with nothing open.
    Unexpected(String),
    /// The template ended with an `if` or `for` still open.
    MissingEnd,
    UnknownFilter(String),
    /// A variable path that doesn't exist, e.g. `user.email`.
    Undefined(String),
    /// A filter or loop given the wrong kind of value.
    Type(String),
}

/// Parses and renders in one step.
///
/// # Errors
/// Any parse or render error.
pub fn render_str(template: &str, ctx: &Context) -> Result<String, Error> {
    let nodes = parse(&lex(template)?)?;
    render(&nodes, ctx)
}
