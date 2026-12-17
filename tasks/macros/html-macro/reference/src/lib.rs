//! `html!`: build an HTML string from Rust-like markup, escaping text.

use std::fmt::{Display, Write};

/// Appends `value` to `out`, escaping `&`, `<`, `>`, `"` and `'`.
pub fn push_escaped(out: &mut String, value: impl Display) {
    let mut text = String::new();
    let _ = write!(text, "{value}");
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
}

/// Builds an HTML `String`. See the task description for the syntax.
#[macro_export]
macro_rules! html {
    (@nodes $o:ident;) => {};

    // text
    (@nodes $o:ident; $text:literal $($rest:tt)*) => {
        $crate::push_escaped(&mut $o, $text);
        $crate::html!(@nodes $o; $($rest)*);
    };
    // interpolated value
    (@nodes $o:ident; ($value:expr) $($rest:tt)*) => {
        $crate::push_escaped(&mut $o, $value);
        $crate::html!(@nodes $o; $($rest)*);
    };
    // unescaped value
    (@nodes $o:ident; @raw($value:expr) $($rest:tt)*) => {
        {
            use ::std::fmt::Write as _;
            let _ = write!($o, "{}", $value);
        }
        $crate::html!(@nodes $o; $($rest)*);
    };
    // loops
    (@nodes $o:ident; @for $p:pat in ($iter:expr) { $($body:tt)* } $($rest:tt)*) => {
        for $p in $iter {
            $crate::html!(@nodes $o; $($body)*);
        }
        $crate::html!(@nodes $o; $($rest)*);
    };
    // conditionals
    (@nodes $o:ident; @if ($cond:expr) { $($yes:tt)* } @else { $($no:tt)* } $($rest:tt)*) => {
        if $cond {
            $crate::html!(@nodes $o; $($yes)*);
        } else {
            $crate::html!(@nodes $o; $($no)*);
        }
        $crate::html!(@nodes $o; $($rest)*);
    };
    (@nodes $o:ident; @if ($cond:expr) { $($yes:tt)* } $($rest:tt)*) => {
        if $cond {
            $crate::html!(@nodes $o; $($yes)*);
        }
        $crate::html!(@nodes $o; $($rest)*);
    };
    // void element
    (@nodes $o:ident; $tag:ident $(($($attrs:tt)*))? ; $($rest:tt)*) => {
        $crate::html!(@open $o; $tag; $($($attrs)*)?);
        $crate::html!(@nodes $o; $($rest)*);
    };
    // element with children
    (@nodes $o:ident; $tag:ident $(($($attrs:tt)*))? { $($body:tt)* } $($rest:tt)*) => {
        $crate::html!(@open $o; $tag; $($($attrs)*)?);
        $crate::html!(@nodes $o; $($body)*);
        $o.push_str(concat!("</", stringify!($tag), ">"));
        $crate::html!(@nodes $o; $($rest)*);
    };

    (@open $o:ident; $tag:ident; $($name:ident = $value:expr),* $(,)?) => {
        $o.push_str(concat!("<", stringify!($tag)));
        $(
            $o.push_str(concat!(" ", stringify!($name), "=\""));
            $crate::push_escaped(&mut $o, $value);
            $o.push('"');
        )*
        $o.push('>');
    };

    // entry point; must come last so it doesn't catch the internal rules
    ($($markup:tt)*) => {{
        let mut out = ::std::string::String::new();
        $crate::html!(@nodes out; $($markup)*);
        out
    }};
}
