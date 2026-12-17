# A `bitfield!` macro

Write the `macro_rules!` macro `bitfield!` in `src/lib.rs`, exported from the
crate. It defines structs that pack named fields into one unsigned integer.
Keep the `Field` type as it is. Standard library only, no procedural macros,
no `unsafe`, no extra crates.

```rust
bitfield! {
    /// Status register.
    pub struct Status(u32) {
        /// Device is ready.
        READY: 1,
        MODE: 3,
        COUNT: 8,
    }

    struct Small(u8) { LOW: 4, HIGH: 4 }
}
```

- One invocation may define any number of structs, or none. Each struct has
  a visibility (any, including none), a name, a storage type (`u8`, `u16`,
  `u32` or `u64`) and a list of `NAME: width` fields. The trailing comma is
  optional. Attributes and doc comments on a struct or a field are kept on
  the generated item.
- Fields are packed from bit 0 upwards in the order written: the first field
  starts at offset 0, and each next one right after the previous one. Each
  width is at least 1, and the total fits in the storage type.
- Each struct is a tuple struct around its storage type and derives `Clone`,
  `Copy`, `PartialEq`, `Eq`, `Hash` and `Default` (all bits zero), plus any
  derives written on it.
- For each field, an associated constant with the field's name, of type
  `Field`, holding its name (as written), offset and width.
- `FIELDS`: an associated `&'static [Field]` listing every field in order.
- `const fn from_bits(bits)` and `const fn bits(self)` convert to and from the
  storage type.
- `get(self, field)` returns the field's value. `set(&mut self, field, value)`
  changes only that field, and panics with a message containing
  `does not fit` if the value needs more bits than the field has.
  `with(self, field, value)` is the same as `set` but returns the new value.
  Values have the storage type.
- `Debug` prints the struct name and every field's value in order, like
  `Status { READY: 0, MODE: 3, COUNT: 9 }`.
- The macro must work when called from other crates and modules, through
  `use` or through its full path.
