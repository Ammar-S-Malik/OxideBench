# A `flags!` macro

Write a `macro_rules!` macro `flags!` in `src/lib.rs`, exported with
`#[macro_export]`, that defines a bit-flag type. No external crates, no proc
macros, no `unsafe`.

```rust
flags! {
    /// Doc comments and other attributes are passed through.
    #[derive(PartialOrd)]
    pub struct Perms: u8 {
        /// Attributes on flags are passed through too.
        READ = 0b001,
        WRITE = 0b010,
        EXEC = 0b100,   // trailing comma optional
    }
}
```

The macro must accept any visibility (`pub`, `pub(crate)`, none), any unsigned
integer type, any number of flags (at least one), and attributes on the type
and on each flag. For the example it generates:

- `struct Perms(u8)` deriving `Clone, Copy, PartialEq, Eq, Hash, Default`
  (`Default` is empty), plus the attributes written by the user.
- Associated constants `Perms::READ`, `Perms::WRITE`, `Perms::EXEC`.
- `const fn`s: `empty()`, `all()` (every defined flag), `bits()`,
  `from_bits(bits) -> Option<Self>` (`None` if any bit isn't a defined flag),
  `from_bits_truncate(bits)` (drops undefined bits), `is_empty()`,
  `contains(other)` (all of `other`'s bits are set), `intersects(other)`
  (any shared bit).
- Methods `insert`, `remove`, `toggle` taking `&mut self` and another value.
- Operators `|`, `&`, `^`, `-` (set difference), and `!` (complement, limited to
  defined flags), plus `|=`, `&=`, `^=` and `-=`.
- `Debug` printing the type name and set flags in definition order:
  `Perms(READ | EXEC)`, and `Perms(empty)` when nothing is set.
