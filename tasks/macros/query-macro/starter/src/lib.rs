//! `query!`: SQL-like syntax checked at compile time, turned into SQL text
//! with `?` placeholders and a list of parameters.

/// A query parameter.
#[derive(Debug, Clone, PartialEq)]
pub enum Param {
    Int(i64),
    Float(f64),
    Text(String),
    Bool(bool),
}

macro_rules! from_int {
    ($($t:ty),*) => { $(
        impl From<$t> for Param {
            fn from(v: $t) -> Self {
                Param::Int(i64::from(v))
            }
        }
    )* };
}

from_int!(i8, i16, i32, i64, u8, u16, u32);

impl From<f64> for Param {
    fn from(v: f64) -> Self {
        Param::Float(v)
    }
}

impl From<bool> for Param {
    fn from(v: bool) -> Self {
        Param::Bool(v)
    }
}

impl From<&str> for Param {
    fn from(v: &str) -> Self {
        Param::Text(v.to_string())
    }
}

impl From<String> for Param {
    fn from(v: String) -> Self {
        Param::Text(v)
    }
}

impl From<&String> for Param {
    fn from(v: &String) -> Self {
        Param::Text(v.clone())
    }
}

/// SQL text plus its parameters, in placeholder order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Query {
    pub sql: String,
    pub params: Vec<Param>,
}

impl Query {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends SQL text.
    pub fn push_sql(&mut self, s: &str) {
        self.sql.push_str(s);
    }

    /// Appends a `?` placeholder and its parameter.
    pub fn push_param(&mut self, p: impl Into<Param>) {
        self.sql.push('?');
        self.params.push(p.into());
    }
}

/// Builds a [`Query`]. See the task description for the grammar.
#[macro_export]
macro_rules! query {
    ($($input:tt)*) => {
        compile_error!("query! is not implemented yet")
    };
}
