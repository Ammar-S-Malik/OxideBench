# A `string_enum!` macro

Write a `macro_rules!` macro `string_enum!` in `src/lib.rs`, exported with
`#[macro_export]`, that defines a fieldless enum whose variants map to fixed
strings. No external crates, no proc macros, no `unsafe`. Keep the
`ParseEnumError` type the starter defines; the generated code must refer to it
so the macro works from other crates.

```rust
string_enum! {
    /// Doc comments and other attributes are passed through.
    #[derive(PartialOrd, Ord)]
    pub enum Color {
        Red = "red",
        /// Attributes on variants are passed through too.
        DarkBlue = "dark-blue",
        Green = "green",   // trailing comma optional
    }
}
```

The macro must accept any visibility, at least one variant, and attributes on
the enum and on each variant. For the example it generates:

- `enum Color { Red, DarkBlue, Green }` deriving `Clone, Copy, Debug,
  PartialEq, Eq, Hash`, plus the attributes written by the user.
- `Color::COUNT: usize`, the number of variants.
- `Color::ALL: [Color; Color::COUNT]`, every variant in definition order.
- `const fn as_str(self) -> &'static str` and `const fn index(self) -> usize`
  (position in definition order, starting at 0).
- `Display`, writing the variant's string.
- `FromStr` with `Err = ParseEnumError`. An unknown string gives
  `ParseEnumError { type_name: "Color", input: <the string> }`. Matching is
  exact (case-sensitive, no trimming).
