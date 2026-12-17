# A `newtype!` macro

Write a `macro_rules!` macro `newtype!` in `src/lib.rs`, exported with
`#[macro_export]`, that declares wrapper types and implements chosen traits
by forwarding to the wrapped value. No external crates, no proc macros, no
`unsafe`.

```rust
newtype! {
    /// Attributes and doc comments pass through.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Meters(pub f64): Add, Sub, Mul<f64>, Display("{:.1} m"), From;

    struct Count(u32): Add, Display, Deref, Sum,;   // trailing comma allowed
    struct Plain(i8);                                // no trait list
}
```

One invocation holds zero or more declarations, each ending in `;`. Each is
`attributes, visibility, struct Name(field-visibility Type)`, optionally
followed by `:` and a comma-separated list of traits. The macro emits the
struct as written (with only the user's attributes, nothing derived) plus,
for each listed trait:

- `Add` / `Sub`: `Name op Name -> Name` on the inner values, plus
  `AddAssign` / `SubAssign`.
- `Mul` / `Div`: `Name op Name -> Name`. `Mul<T>` / `Div<T>`:
  `Name op T -> Name` (the inner value times / divided by the `T`).
- `Neg`: `-Name -> Name`.
- `Display`: forwards to the inner value's `Display`, so format flags such
  as width apply. `Display("fmt")`: writes the inner value with that format
  string, which has one placeholder.
- `From`: both `From<Inner> for Name` and `From<Name> for Inner`.
- `Deref` (`Target = Inner`) and `AsRef<Inner>`.
- `FromStr`: parses the inner type; `Err` is the inner type's `Err`.
- `Sum`: summing an iterator of `Name` sums the inner values.
- Any other trait name is a compile error mentioning the name.

Use fully qualified paths (`::core::...`) so the macro works wherever it is
invoked, including inside other modules, without the caller importing
anything.
