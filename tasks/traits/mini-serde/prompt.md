# A tiny serialization framework

`src/lib.rs` defines the traits of a small serde-like framework: data
implements `Serialize`, and output formats implement `Serializer` (with
`SerializeSeq` and `SerializeMap` for compound values). Keep these traits
exactly as they are, and fill in the rest. Standard library only, no extra
crates, no `unsafe`.

1. Implement `Serialize` for: `bool`; `i8`..`i64` (via `serialize_i64`);
   `u8`..`u64` and `usize` (via `serialize_u64`); `f32`, `f64`; `str`,
   `String`, `char` (as a string); `&T`, `Box<T>` (for `T: ?Sized`);
   `Option<T>` (`None` via `serialize_none`, `Some(v)` as `v`); `[T]`,
   `[T; N]`, `Vec<T>` (sequences with `Some(len)`); tuples of 1 to 4
   elements (sequences); `BTreeMap<K, V>` and `HashMap<K, V, H>` (maps with
   `Some(len)`; a `HashMap` writes its entries in ascending key order, so
   it needs `K: Ord`).
2. Implement `Serializer` for `Json<'a>`, writing compact JSON (no spaces)
   to `out`, and make `to_json` use it. Floats use Rust's `{:?}` format
   (`1.0`, `2.5`); NaN and infinities are `JsonError::NonFinite`. Strings
   escape `"` and `\`, use `\n`, `\t`, `\r`, and `\u00XX` (lower-case hex)
   for other control characters below U+0020. Map keys become JSON strings:
   strings as they are, integers in decimal; any other key is
   `JsonError::BadKey`.
3. Implement `Serializer` for `Count`, with `Ok = usize`, and make
   `count_values` use it: each bool, number, string and none counts 1;
   sequences and maps add up their contents, keys included.
