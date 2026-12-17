# A C string API

`src/lib.rs` declares a small C-callable API for string handling: functions
exported with `#[unsafe(no_mangle)] pub unsafe extern "C" fn` that take and
return NUL-terminated C strings. Implement each `todo!()` so the function
does what its doc comment says, including the null-pointer cases. Keep every
signature, the exported names and `StrList`'s `#[repr(C)]` layout. Standard
library only; give every `unsafe` block a `// SAFETY:` comment.

Memory rules: everything this library returns (`StrList` items and the array
holding them, strings from `oxb_join`) is allocated by Rust and must be
released only through `oxb_list_free` / `oxb_string_free`, which must free
all of it. The tests run under Miri, so leaks, double frees, out-of-bounds
access or other undefined behaviour fail the task.

Bytes are treated as raw bytes: `sep` in `oxb_split` is a single byte, and
`oxb_upper_in_place` changes only the ASCII letters `a`–`z`, leaving every
other byte (including those of non-ASCII UTF-8 characters) as it was.
