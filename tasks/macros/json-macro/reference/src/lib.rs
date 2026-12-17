//! A small JSON value type.

use std::fmt;

/// A JSON value. Objects keep their entries in insertion order.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
}

impl From<bool> for Value {
    fn from(b: bool) -> Self {
        Self::Bool(b)
    }
}

impl From<f64> for Value {
    fn from(n: f64) -> Self {
        Self::Number(n)
    }
}

impl From<i32> for Value {
    fn from(n: i32) -> Self {
        Self::Number(f64::from(n))
    }
}

impl From<u32> for Value {
    fn from(n: u32) -> Self {
        Self::Number(f64::from(n))
    }
}

impl From<usize> for Value {
    fn from(n: usize) -> Self {
        Self::Number(n as f64)
    }
}

impl From<&str> for Value {
    fn from(s: &str) -> Self {
        Self::String(s.to_owned())
    }
}

impl From<String> for Value {
    fn from(s: String) -> Self {
        Self::String(s)
    }
}

impl<T: Into<Value>> From<Option<T>> for Value {
    fn from(o: Option<T>) -> Self {
        o.map_or(Self::Null, Into::into)
    }
}

impl<T: Into<Value>> From<Vec<T>> for Value {
    fn from(v: Vec<T>) -> Self {
        Self::Array(v.into_iter().map(Into::into).collect())
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Null => f.write_str("null"),
            Self::Bool(b) => write!(f, "{b}"),
            Self::Number(n) => write!(f, "{n}"),
            Self::String(s) => write!(f, "{s:?}"),
            Self::Array(items) => {
                f.write_str("[")?;
                for (i, v) in items.iter().enumerate() {
                    if i > 0 {
                        f.write_str(",")?;
                    }
                    write!(f, "{v}")?;
                }
                f.write_str("]")
            }
            Self::Object(entries) => {
                f.write_str("{")?;
                for (i, (k, v)) in entries.iter().enumerate() {
                    if i > 0 {
                        f.write_str(",")?;
                    }
                    write!(f, "{k:?}:{v}")?;
                }
                f.write_str("}")
            }
        }
    }
}
/// Builds a [`Value`] from JSON-like syntax.
#[macro_export]
macro_rules! json {
    (null) => {
        $crate::Value::Null
    };
    (true) => {
        $crate::Value::Bool(true)
    };
    (false) => {
        $crate::Value::Bool(false)
    };
    ([ $($items:tt)* ]) => {
        $crate::Value::Array($crate::__json_array!(@done [] @cur [] $($items)*))
    };
    ({ $($entries:tt)* }) => {
        $crate::Value::Object($crate::__json_object!(@done [] $($entries)*))
    };
    ($other:expr) => {
        $crate::Value::from($other)
    };
}

/// Splits array items on top-level commas. `@cur` collects the tokens of the
/// item being read.
#[doc(hidden)]
#[macro_export]
macro_rules! __json_array {
    (@done [$($done:expr,)*] @cur []) => {
        ::std::vec![$($done),*]
    };
    (@done [$($done:expr,)*] @cur [$($cur:tt)+]) => {
        ::std::vec![$($done,)* $crate::json!($($cur)+)]
    };
    (@done [$($done:expr,)*] @cur [$($cur:tt)+] , $($rest:tt)*) => {
        $crate::__json_array!(@done [$($done,)* $crate::json!($($cur)+),] @cur [] $($rest)*)
    };
    (@done [$($done:expr,)*] @cur [$($cur:tt)*] $next:tt $($rest:tt)*) => {
        $crate::__json_array!(@done [$($done,)*] @cur [$($cur)* $next] $($rest)*)
    };
}

/// Reads `"key": value` entries, splitting values on top-level commas.
#[doc(hidden)]
#[macro_export]
macro_rules! __json_object {
    (@done [$($done:expr,)*]) => {
        ::std::vec![$($done),*]
    };
    (@done [$($done:expr,)*] $key:literal : $($rest:tt)*) => {
        $crate::__json_object!(@done [$($done,)*] @key $key @cur [] $($rest)*)
    };
    (@done [$($done:expr,)*] @key $key:literal @cur [$($cur:tt)+]) => {
        ::std::vec![$($done,)* (::std::string::String::from($key), $crate::json!($($cur)+))]
    };
    (@done [$($done:expr,)*] @key $key:literal @cur [$($cur:tt)+] , $($rest:tt)*) => {
        $crate::__json_object!(
            @done [$($done,)* (::std::string::String::from($key), $crate::json!($($cur)+)),]
            $($rest)*
        )
    };
    (@done [$($done:expr,)*] @key $key:literal @cur [$($cur:tt)*] $next:tt $($rest:tt)*) => {
        $crate::__json_object!(@done [$($done,)*] @key $key @cur [$($cur)* $next] $($rest)*)
    };
}
