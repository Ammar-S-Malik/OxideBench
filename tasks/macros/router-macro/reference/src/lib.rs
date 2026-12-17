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
    let parts: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    let mut params = Params::default();
    let mut i = 0;
    for seg in pattern {
        match *seg {
            Seg::Lit(lit) => {
                if parts.get(i) != Some(&lit) {
                    return None;
                }
            }
            Seg::Param(name) => params.0.push((name, (*parts.get(i)?).to_string())),
            Seg::Rest(name) => {
                if i >= parts.len() {
                    return None;
                }
                params.0.push((name, parts[i..].join("/")));
                return Some(params);
            }
        }
        i += 1;
    }
    (i == parts.len()).then_some(params)
}

#[macro_export]
macro_rules! router {
    (fn $dispatch:ident; fn $list:ident; $($routes:tt)*) => {
        $crate::router!(@route [$dispatch $list] [] $($routes)*);
    };

    // Start a route: read its method, then munch its path.
    (@route $names:tt [$($done:tt)*] $method:ident $($rest:tt)*) => {
        $crate::router!(@path $names [$($done)*] $method [] $($rest)*);
    };
    // No routes left.
    (@route [$dispatch:ident $list:ident] [$(($method:ident [$($seg:expr,)*] $handler:path))*]) => {
        /// Calls the first route whose method and pattern match, passing
        /// the captured parameters.
        pub fn $dispatch(method: &str, path: &str) -> ::core::option::Option<::std::string::String> {
            $(
                if method == ::core::stringify!($method) {
                    let pattern: &[$crate::Seg] = &[$($seg,)*];
                    if let ::core::option::Option::Some(params) = $crate::match_segments(pattern, path) {
                        return ::core::option::Option::Some($handler(&params));
                    }
                }
            )*
            ::core::option::Option::None
        }

        /// Every route as `METHOD /pattern`, in order.
        pub fn $list() -> ::std::vec::Vec<::std::string::String> {
            ::std::vec![$(
                ::std::format!("{} {}", ::core::stringify!($method), $crate::show(&[$($seg,)*]))
            ),*]
        }
    };

    (@path $names:tt $done:tt $method:ident [$($seg:tt)*] / : $name:ident $($rest:tt)*) => {
        $crate::router!(@path $names $done $method [$($seg)* $crate::Seg::Param(::core::stringify!($name)),] $($rest)*);
    };
    (@path $names:tt $done:tt $method:ident [$($seg:tt)*] / * $name:ident $($rest:tt)*) => {
        $crate::router!(@path $names $done $method [$($seg)* $crate::Seg::Rest(::core::stringify!($name)),] $($rest)*);
    };
    (@path $names:tt $done:tt $method:ident [$($seg:tt)*] / $lit:literal $($rest:tt)*) => {
        $crate::router!(@path $names $done $method [$($seg)* $crate::Seg::Lit($lit),] $($rest)*);
    };
    (@path $names:tt $done:tt $method:ident [$($seg:tt)*] / $word:ident $($rest:tt)*) => {
        $crate::router!(@path $names $done $method [$($seg)* $crate::Seg::Lit(::core::stringify!($word)),] $($rest)*);
    };
    // A bare `/` (the root route).
    (@path $names:tt $done:tt $method:ident [$($seg:tt)*] / => $($rest:tt)*) => {
        $crate::router!(@path $names $done $method [$($seg)*] => $($rest)*);
    };
    (@path $names:tt [$($done:tt)*] $method:ident $segs:tt => $handler:path , $($rest:tt)*) => {
        $crate::router!(@route $names [$($done)* ($method $segs $handler)] $($rest)*);
    };
    (@path $names:tt [$($done:tt)*] $method:ident $segs:tt => $handler:path) => {
        $crate::router!(@route $names [$($done)* ($method $segs $handler)]);
    };
}

/// Renders a pattern as `/a/:b/*c` (`/` when empty).
#[doc(hidden)]
#[must_use]
pub fn show(segs: &[Seg]) -> String {
    let mut s = String::new();
    for seg in segs {
        s.push('/');
        match seg {
            Seg::Lit(l) => s.push_str(l),
            Seg::Param(n) => {
                s.push(':');
                s.push_str(n);
            }
            Seg::Rest(n) => {
                s.push('*');
                s.push_str(n);
            }
        }
    }
    if s.is_empty() {
        s.push('/');
    }
    s
}
