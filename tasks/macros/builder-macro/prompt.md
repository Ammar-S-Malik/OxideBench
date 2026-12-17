# A `builder!` macro

Write a `macro_rules!` macro `builder!` in `src/lib.rs`, exported with
`#[macro_export]`, that defines a struct together with a builder for it. No
external crates, no proc macros, no `unsafe`. Keep the `MissingField` type the
starter defines; the generated code must refer to it so the macro works from
other crates.

```rust
builder! {
    /// Attributes on the struct are passed through.
    #[derive(Debug, Clone, PartialEq)]
    pub struct Server => ServerBuilder {
        /// Field attributes and visibility are passed through too.
        pub host: String,
        port: u16 = 8080,
        pub tags: Vec<String> = vec!["default".to_owned()],
    }
}
```

The name after `=>` is the builder type. Each field may have a default
(`= expr`); fields without one are required. The macro must accept any
visibility on the struct and on each field, attributes on both, at least one
field, and an optional trailing comma. For the example it generates:

- `struct Server` with the fields as written, plus the user's attributes.
- `struct ServerBuilder` with the same visibility as `Server`, implementing
  `Default` (nothing set).
- `Server::builder() -> ServerBuilder`.
- For each field, a builder method with the field's name that takes
  `impl Into<FieldType>` and returns the builder by value, so calls chain:
  `Server::builder().host("example.org").port(9000u16).build()`. Setting a
  field twice keeps the last value.
- `ServerBuilder::build(self) -> Result<Server, MissingField>`. A default is
  only evaluated if its field wasn't set. If required fields are missing, the
  error names the first missing one in field order:
  `MissingField("host")`.
