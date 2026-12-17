# Fix the JSON library

This crate is a small JSON library: a value type with compact printing, a
parser, JSON Pointer (RFC 6901) and part of JSON Patch (RFC 6902). It is
split across `src/lib.rs`, `src/value.rs`, `src/parse.rs`, `src/pointer.rs`
and `src/patch.rs`. Users have reported the bugs below. Find and fix them,
wherever they are. Keep every public name and signature. Standard library
only, no `unsafe`.

**Bug reports**

1. "The pointer `/~01` should find the key `~1`, but it looks for `/`."
2. "`\"a\/b\"` is valid JSON but fails to parse."
3. "`1e-3` fails to parse."
4. "Adding at `/list/-` should append to the array, but it fails."
5. "`/arr/01` finds element 1; leading zeros should be rejected."
6. "When a later operation in a patch fails, the earlier ones stay applied."
7. "Printing a string that contains a double quote produces invalid JSON."

**How it is supposed to work**

- `parse` reads one JSON document per RFC 8259, with whitespace around it,
  and reports the byte offset of the first problem. A repeated object key
  replaces the earlier value in place. Objects keep key order.
- `Display` prints compact JSON. Numbers use Rust's `Display` for `f64`.
  Strings escape `"` and `\`, use `\n`, `\r`, `\t`, and `\u00XX` (lower-case
  hex) for other control characters below U+0020.
- `Pointer::parse` accepts `""` (the whole document) or `/`-separated
  tokens, where `~1` means `/` and `~0` means `~` (any other `~` is a
  `Syntax` error). An array index must be `0` or digits without a leading
  zero (`BadIndex` otherwise). `Display` encodes a pointer back.
- `apply_patch` applies operations in order. `add` sets an object member
  or inserts into an array before the given index (`-` appends; an index
  past the end is `NotFound`); `remove`, `replace`, `copy` and `test` work
  as in RFC 6902; `move` removes then adds, and moving a value into one of
  its own children is `MoveIntoChild`. Either every operation succeeds or
  the document is left exactly as it was.
