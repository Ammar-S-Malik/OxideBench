# Finish moving a crate to edition 2024

`src/lib.rs` compiled and passed its tests on edition 2021. `Cargo.toml` now
says `edition = "2024"`, and the crate no longer compiles. Make it compile on
edition 2024 and keep every documented behaviour, including the ones in doc
comments. Some behaviour can change on the new edition without a compiler
error, so check the whole file.

- Keep `edition = "2024"`, and don't add attributes that switch lints or
  edition behaviour off.
- Keep every public name and what each returns. A method whose name became a
  keyword keeps its name; callers may use a raw identifier (`r#name`).
- `word_lengths` must not keep `words` borrowed: callers may change the vector
  while the returned iterator is still alive.

Standard library only, no `unsafe`.
