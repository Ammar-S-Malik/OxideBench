//! `html!`: build an HTML string from Rust-like markup, escaping text.

use std::fmt::Display;

/// Appends `value` to `out`, escaping `&`, `<`, `>`, `"` and `'`.
pub fn push_escaped(out: &mut String, value: impl Display) {
    let _ = (out, value.to_string());
    todo!()
}

/// Builds an HTML `String`. See the task description for the syntax.
#[macro_export]
macro_rules! html {
    ($($markup:tt)*) => {
        compile_error!("html! is not implemented yet")
    };
}
