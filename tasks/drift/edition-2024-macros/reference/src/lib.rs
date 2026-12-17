//! Small helpers written for Rust 2021, now in a 2024-edition crate.

/// Describes the shape of its argument: `_` is `"placeholder"`, a `const`
/// block is `"const block"`, any other expression is `"expr"`.
#[macro_export]
macro_rules! shape {
    (_) => {
        "placeholder"
    };
    (const $b:block) => {
        "const block"
    };
    ($e:expr) => {
        "expr"
    };
}

/// Builds a `Vec<String>` of the arguments' `Display` text, skipping `_`.
#[macro_export]
macro_rules! labels {
    () => { ::std::vec::Vec::<::std::string::String>::new() };
    ($($item:tt),+ $(,)?) => {{
        let mut v = ::std::vec::Vec::<::std::string::String>::new();
        $( $crate::labels!(@one v $item); )+
        v
    }};
    (@one $v:ident _) => {};
    (@one $v:ident $e:expr) => {
        $v.push(::std::string::ToString::to_string(&$e));
    };
}

/// Pairs a name with a value: `pair!(x = 5)` is `("x", 5)`.
#[macro_export]
macro_rules! pair {
    ($name:ident = $value:expr) => {
        (::core::stringify!($name), $value)
    };
}

/// The sum of a boxed slice.
#[must_use]
pub fn total(xs: Box<[u32]>) -> u32 {
    xs.into_iter().sum()
}

/// The values of a boxed slice that are longer than `min`, by value.
#[must_use]
pub fn long_words(words: Box<[String]>, min: usize) -> Vec<String> {
    words.into_iter().filter(|w| w.len() > min).collect()
}

/// Every value of a boxed slice, paired with its index, as owned values.
#[must_use]
pub fn indexed<T: Clone>(items: Box<[T]>) -> Vec<(usize, T)> {
    items.into_iter().enumerate().collect()
}
