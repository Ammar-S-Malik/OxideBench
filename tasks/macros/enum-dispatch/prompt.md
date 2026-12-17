# An `enum_dispatch!` macro

Write the `macro_rules!` macro `enum_dispatch!` in `src/lib.rs`, exported
from the crate. It defines an enum whose variants each wrap one type, and
implements traits for the enum by forwarding each method to the wrapped
value, so callers get trait dispatch without `dyn`. Standard library only, no
procedural macros, no `unsafe`, no extra crates.

```rust
enum_dispatch! {
    /// Any shape.
    #[derive(Debug, Clone)]
    pub enum AnyShape {
        Circle(Circle),
        Square(Square),
    }

    impl Shape {
        fn area(&self) -> f64;
        fn scale(&mut self, k: f64);
        fn describe(&self, prefix: &str, precise: bool) -> String;
    }

    impl std::fmt::Display {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result;
    }
}
```

- The enum has any visibility, attributes and doc comments (all kept, also
  on variants), and at least two variants of the form `Name(Type)`; the
  trailing comma is optional.
- After it come zero or more `impl <trait path> { ... }` blocks listing
  method signatures, each ending in `;`. Each block becomes an
  `impl <trait> for <enum>` whose methods call the same method on the
  wrapped value. A method takes `&self` or `&mut self`, then any number of
  `name: Type` arguments (trailing comma allowed), and may or may not have a
  return type. The trait may be named by any path, and need not be imported
  where the macro is called.
- For each variant: `From<Type> for Enum`, and `TryFrom<Enum> for Type` whose
  error gives the enum back unchanged when it holds another variant.
- `variant_name(&self) -> &'static str` on the enum, returning the variant's
  name as written.
- The macro must work when called from other crates and modules, through
  `use` or through its full path.
