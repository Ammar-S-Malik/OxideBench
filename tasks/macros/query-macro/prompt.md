# A `query!` macro

`src/lib.rs` provides `Param` (with `From` conversions) and `Query` (SQL text
plus parameters, with `push_sql` and `push_param`). Write the
`macro_rules!` macro `query!`, exported with `#[macro_export]`, which turns
SQL-like tokens into a `Query` expression. No external crates, no proc
macros, no `unsafe`. Don't change `Param` or `Query`.

Grammar (keywords in capitals, exactly as written):

```text
query!( SELECT columns FROM table [WHERE cond] [ORDER BY order] [LIMIT n] )
query!( DELETE FROM table [WHERE cond] [ORDER BY order] [LIMIT n] )

columns := `*` | column {, column}
cond    := term {(AND | OR) term}
term    := `(` cond `)` | NOT term
         | column IS NULL | column IS NOT NULL
         | column IN ( value {, value} [,] )
         | column op value          op: = != < <= > >= LIKE, NOT LIKE
value   := literal | `(` Rust expression `)` | column
order   := column [ASC | DESC] {, column [ASC | DESC]}
n       := integer literal | `(` Rust expression `)`
```

Output SQL text, built left to right:
- Keywords, columns and the table are written as given. Single spaces
  separate parts; `, ` separates list items; groups are `(...)` with no
  inner padding. For example
  `SELECT id, name FROM users WHERE (a = ? OR b IS NULL) AND NOT c IN (?, ?) ORDER BY id DESC, name LIMIT ?`.
- A literal value or a parenthesised expression becomes a `?` placeholder
  and a parameter (converted with `Param::from`), in the order they appear.
  Each expression is evaluated exactly once, in order. A bare identifier as
  a value is a column name, written into the SQL.
- `LIMIT` with an integer literal writes the number; with a parenthesised
  expression it writes `?` and adds a parameter.

The macro must work when only `query!` is in scope (or called by path),
without the caller importing `Query` or `Param`.
