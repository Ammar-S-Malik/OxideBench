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
    // ---- columns -------------------------------------------------------
    (@cols $q:ident FROM $table:ident $($rest:tt)*) => {
        $q.push_sql(" FROM ");
        $q.push_sql(::core::stringify!($table));
        $crate::query!(@tail $q $($rest)*);
    };
    (@cols $q:ident * $($rest:tt)*) => {
        $q.push_sql("*");
        $crate::query!(@cols $q $($rest)*);
    };
    (@cols $q:ident , $($rest:tt)*) => {
        $q.push_sql(", ");
        $crate::query!(@cols $q $($rest)*);
    };
    (@cols $q:ident $col:ident $($rest:tt)*) => {
        $q.push_sql(::core::stringify!($col));
        $crate::query!(@cols $q $($rest)*);
    };
    // ---- after the table -------------------------------------------------
    (@tail $q:ident WHERE $($rest:tt)*) => {
        $q.push_sql(" WHERE ");
        $crate::query!(@cond $q $($rest)*);
    };
    (@tail $q:ident $($rest:tt)*) => {
        $crate::query!(@order_by $q $($rest)*);
    };
    // ---- conditions ------------------------------------------------------
    (@cond $q:ident ( $($group:tt)+ ) $($rest:tt)*) => {
        $q.push_sql("(");
        $crate::query!(@cond $q $($group)+);
        $q.push_sql(")");
        $crate::query!(@after $q $($rest)*);
    };
    (@cond $q:ident NOT $($rest:tt)*) => {
        $q.push_sql("NOT ");
        $crate::query!(@cond $q $($rest)*);
    };
    (@cond $q:ident $col:ident IS NOT NULL $($rest:tt)*) => {
        $q.push_sql(::core::concat!(::core::stringify!($col), " IS NOT NULL"));
        $crate::query!(@after $q $($rest)*);
    };
    (@cond $q:ident $col:ident IS NULL $($rest:tt)*) => {
        $q.push_sql(::core::concat!(::core::stringify!($col), " IS NULL"));
        $crate::query!(@after $q $($rest)*);
    };
    (@cond $q:ident $col:ident IN ( $first:tt $(, $more:tt)* $(,)? ) $($rest:tt)*) => {
        $q.push_sql(::core::concat!(::core::stringify!($col), " IN ("));
        $crate::query!(@val $q $first);
        $( $q.push_sql(", "); $crate::query!(@val $q $more); )*
        $q.push_sql(")");
        $crate::query!(@after $q $($rest)*);
    };
    (@cond $q:ident $col:ident NOT LIKE $v:tt $($rest:tt)*) => {
        $crate::query!(@cmp $q $col " NOT LIKE " $v $($rest)*);
    };
    (@cond $q:ident $col:ident LIKE $v:tt $($rest:tt)*) => {
        $crate::query!(@cmp $q $col " LIKE " $v $($rest)*);
    };
    (@cond $q:ident $col:ident = $v:tt $($rest:tt)*) => {
        $crate::query!(@cmp $q $col " = " $v $($rest)*);
    };
    (@cond $q:ident $col:ident != $v:tt $($rest:tt)*) => {
        $crate::query!(@cmp $q $col " != " $v $($rest)*);
    };
    (@cond $q:ident $col:ident <= $v:tt $($rest:tt)*) => {
        $crate::query!(@cmp $q $col " <= " $v $($rest)*);
    };
    (@cond $q:ident $col:ident >= $v:tt $($rest:tt)*) => {
        $crate::query!(@cmp $q $col " >= " $v $($rest)*);
    };
    (@cond $q:ident $col:ident < $v:tt $($rest:tt)*) => {
        $crate::query!(@cmp $q $col " < " $v $($rest)*);
    };
    (@cond $q:ident $col:ident > $v:tt $($rest:tt)*) => {
        $crate::query!(@cmp $q $col " > " $v $($rest)*);
    };
    (@cmp $q:ident $col:ident $op:literal $v:tt $($rest:tt)*) => {
        $q.push_sql(::core::concat!(::core::stringify!($col), $op));
        $crate::query!(@val $q $v);
        $crate::query!(@after $q $($rest)*);
    };
    (@val $q:ident ( $e:expr )) => {
        $q.push_param($e);
    };
    (@val $q:ident $l:literal) => {
        $q.push_param($l);
    };
    (@val $q:ident $c:ident) => {
        $q.push_sql(::core::stringify!($c));
    };
    (@after $q:ident AND $($rest:tt)*) => {
        $q.push_sql(" AND ");
        $crate::query!(@cond $q $($rest)*);
    };
    (@after $q:ident OR $($rest:tt)*) => {
        $q.push_sql(" OR ");
        $crate::query!(@cond $q $($rest)*);
    };
    (@after $q:ident $($rest:tt)*) => {
        $crate::query!(@order_by $q $($rest)*);
    };
    // ---- ORDER BY and LIMIT ----------------------------------------------
    (@order_by $q:ident ORDER BY $($rest:tt)*) => {
        $q.push_sql(" ORDER BY ");
        $crate::query!(@order $q $($rest)*);
    };
    (@order_by $q:ident $($rest:tt)*) => {
        $crate::query!(@limit $q $($rest)*);
    };
    (@order $q:ident $col:ident DESC $($rest:tt)*) => {
        $q.push_sql(::core::concat!(::core::stringify!($col), " DESC"));
        $crate::query!(@order_next $q $($rest)*);
    };
    (@order $q:ident $col:ident ASC $($rest:tt)*) => {
        $q.push_sql(::core::concat!(::core::stringify!($col), " ASC"));
        $crate::query!(@order_next $q $($rest)*);
    };
    (@order $q:ident $col:ident $($rest:tt)*) => {
        $q.push_sql(::core::stringify!($col));
        $crate::query!(@order_next $q $($rest)*);
    };
    (@order_next $q:ident , $($rest:tt)*) => {
        $q.push_sql(", ");
        $crate::query!(@order $q $($rest)*);
    };
    (@order_next $q:ident $($rest:tt)*) => {
        $crate::query!(@limit $q $($rest)*);
    };
    (@limit $q:ident) => {};
    (@limit $q:ident LIMIT ( $e:expr )) => {
        $q.push_sql(" LIMIT ");
        $q.push_param($e);
    };
    (@limit $q:ident LIMIT $n:literal) => {
        $q.push_sql(::core::concat!(" LIMIT ", $n));
    };
    (@limit $q:ident $($bad:tt)+) => {
        ::core::compile_error!(::core::concat!(
            "query!: unexpected `",
            ::core::stringify!($($bad)+),
            "`"
        ));
    };
    // ---- entry points ----------------------------------------------------
    (SELECT $($rest:tt)+) => {{
        let mut q = $crate::Query::new();
        q.push_sql("SELECT ");
        $crate::query!(@cols q $($rest)+);
        q
    }};
    (DELETE FROM $table:ident $($rest:tt)*) => {{
        let mut q = $crate::Query::new();
        q.push_sql(::core::concat!("DELETE FROM ", ::core::stringify!($table)));
        $crate::query!(@tail q $($rest)*);
        q
    }};
}
