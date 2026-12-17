# A binary codec built from trait impls

`src/lib.rs` defines the traits `Encode` and `Decode` and the error type
`DecodeError`. Implement them for the types below, plus `to_bytes` and
`from_bytes`, so that nested types such as `Vec<(String, Option<[u16; 2]>)>`
work automatically. Standard library only, no `unsafe`, no macros from other
crates (your own `macro_rules!` are fine). Keep the traits, `DecodeError` and
the function signatures as they are.

| Type | Encoding |
|---|---|
| `u8`, `u16`, `u32`, `u64`, `i32`, `i64` | Little-endian, fixed width. |
| `bool` | One byte, `0` or `1`. Any other byte is `InvalidBool(byte)`. |
| `str`, `String` | Byte length as a `u32`, then the UTF-8 bytes. Bad UTF-8 is `InvalidUtf8`. |
| `Option<T>` | A tag byte, `0` for `None` or `1` followed by the value. Any other tag is `InvalidTag(byte)`. |
| `[T]`, `Vec<T>` | Item count as a `u32`, then each item. |
| `[T; N]` | The `N` items, no count. |
| `(A, B)`, `(A, B, C)` | Each item in order. |
| `&T`, `Box<T>` | As `T`. |

- `Encode` is implemented for all of these (including the unsized `str` and
  `[T]`, and `&T` and `Box<T>` for unsized `T`). `Decode` for all of them
  except `str`, `[T]` and `&T`.
- Running out of input anywhere is `UnexpectedEnd`. A count prefix bigger
  than the input could hold must fail with `UnexpectedEnd` rather than try to
  allocate that much.
- `to_bytes(&value)` returns the encoding. `from_bytes(bytes)` decodes one
  value and fails with `TrailingBytes(n)` if `n` bytes are left over.
