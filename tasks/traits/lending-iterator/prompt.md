# A lending iterator with generic associated types

A *lending* iterator hands out items that borrow from the iterator itself, so
each item must be dropped before `next` is called again. `Iterator` can't
express this; a generic associated type can.

`src/lib.rs` defines the trait:

```rust
pub trait LendingIterator {
    type Item<'a> where Self: 'a;
    fn next(&mut self) -> Option<Self::Item<'_>>;
    fn count(self) -> usize where Self: Sized;
}
```

Implement:

1. The provided method `count` (number of remaining items) as a default
   method on the trait.
2. `WindowsMut<'s, T>` and `windows_mut(slice, size)`: lends **overlapping
   mutable** windows of `size` elements: `slice[0..size]`, `slice[1..size+1]`,
   and so on. A window can be modified, and later windows see the changes.
   No windows if `size > slice.len()`. `windows_mut` panics if `size == 0`.
3. `LineReader<R>` for any `R: BufRead`, with `LineReader::new(reader)`: lends
   each line as `std::io::Result<&str>` without the trailing `\n` or `\r\n`.
   It must reuse **one internal `String` buffer** for every line instead of
   allocating a new `String` per line. It ends when the reader is exhausted;
   a read error is returned as `Some(Err(e))`.

Keep the trait and the public names. Use only the standard library and no
`unsafe`.
