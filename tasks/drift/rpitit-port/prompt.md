# Port a trait to `impl Trait` and `async fn`

`src/lib.rs` defines a `Source` trait written before Rust 1.75, returning a
boxed iterator and a boxed future. Rust 1.75 allows `impl Trait` in a trait
method's return type and `async fn` in traits. Port the crate so that
implementors write:

```rust
impl Source for MySource {
    fn name(&self) -> String { /* ... */ }
    fn ids(&self) -> impl Iterator<Item = u32> + '_ { /* ... */ }
    async fn fetch(&self, id: u32) -> Option<String> { /* ... */ }
}
```

with no boxing and no `Pin`. Then update `VecSource`, `MapSource` and the
helper functions to match. The helpers become generic over `S: Source`
instead of taking `&dyn Source`, but keep their names, other parameters and
return types. Behaviour doesn't change:

- `total_ids(&source)` counts the ids.
- `fetch_all(&source)` fetches every id in `ids()` order, one at a time, and
  returns `(id, value)` pairs, skipping ids that fetch `None`.
- `first_match(&source, needle)` returns the first fetched value (in `ids()`
  order) that contains `needle`.

Standard library only, no `unsafe`, no extra crates.
