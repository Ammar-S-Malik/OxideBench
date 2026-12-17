//! `router!` turns a table of routes into a dispatch function.

/// One segment of a route pattern.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seg {
    /// Must equal the path segment.
    Lit(&'static str),
    /// `:name`, captures one segment.
    Param(&'static str),
    /// `*name`, captures all remaining segments (at least one), joined by `/`.
    Rest(&'static str),
}

/// Captured parameters, in pattern order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Params(pub Vec<(&'static str, String)>);

impl Params {
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v.as_str())
    }
}

/// Matches a path against a pattern. The path is split on `/`, ignoring
/// empty segments, so `/users/` and `users` both mean `["users"]`.
#[must_use]
pub fn match_segments(pattern: &[Seg], path: &str) -> Option<Params> {
    let _ = (pattern, path);
    todo!()
}

#[macro_export]
macro_rules! router {
    ($($input:tt)*) => {
        ::core::compile_error!("router! is not implemented yet");
    };
}
