# Lifetimes captured by `impl Trait` in Rust 2024

`src/lib.rs` compiles, but since the crate moved to the 2024 edition its
callers no longer can: code like this is now rejected because the
iterator is treated as borrowing `prefix`, even though it doesn't:

```rust
let names = {
    let prefix = String::from("A");
    catalog.names_with_prefix(&prefix)   // error: `prefix` does not live long enough
};
```

Fix the return types so that each result borrows only what it really
needs, as each doc comment says:

- `names_with_prefix` and `ids_tagged` borrow the catalogue, not the
  prefix or tag list;
- `price_list` and `in_price_range` borrow nothing, so they keep working
  after the catalogue is dropped or replaced;
- `fields` borrows the line, not the separator.

Keep the function names, parameters and what they return (they must stay
`impl Iterator`/`impl Fn` types with the same items; don't box them or
collect into a `Vec`). Behaviour must not change. Standard library only,
no `unsafe`, and keep `edition = "2024"`.
