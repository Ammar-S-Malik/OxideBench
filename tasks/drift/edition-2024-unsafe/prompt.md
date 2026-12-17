# Finish moving a crate to the 2024 edition

`src/lib.rs` was written for the 2021 edition. Its `Cargo.toml` now says
`edition = "2024"`, and it no longer compiles. Make it compile on Rust 1.100
with edition 2024 and keep its behaviour and public API: every public name,
signature and the `extern "C"` ABI of `oxb_double`. Don't change the edition
back. Standard library only, no extra crates.

Keep `unsafe` to what the 2024 edition requires, and give each remaining
`unsafe` block a `// SAFETY:` comment. Besides that:

- `record` and `events` must be safe to call from several threads at once.
- `oxb_double` must stay exported under that exact, unmangled symbol name.
- `check_all` checks each item the way `parse_or_default::<u8>` would and
  returns the item count, or the first error.

More errors may show up once these are fixed. The compiler says:

```text
error: extern blocks must be unsafe
  --> src/lib.rs:21:1
   |
21 |   extern "C" {
   |   ^
   |   |
   |  _help: needs `unsafe` before the extern keyword: `unsafe`
   | |
22 | |     fn abs(x: i32) -> i32;
23 | | }
   | |_^

error: unsafe attribute used without unsafe
  --> src/lib.rs:32:3
   |
32 | #[no_mangle]
   |   ^^^^^^^^^ usage of unsafe attribute
   |
help: wrap the attribute in `unsafe(...)`
   |
32 | #[unsafe(no_mangle)]
   |   +++++++         +

error[E0277]: the trait bound `!: Default` is not satisfied
  --> src/lib.rs:60:9
   |
60 |         parse_or_default(s)?;
   |         ^^^^^^^^^^^^^^^^^^^ the trait `Default` is not implemented for `!`
   |
   = note: this error might have been caused by changes to Rust's type-inference algorithm (see issue #148922 <https://github.com/rust-lang/rust/issues/148922> for more information)
   = help: you might have intended to use the type `()` here instead
note: required by a bound in `parse_or_default`
  --> src/lib.rs:49:28
   |
49 | pub fn parse_or_default<T: Default + std::str::FromStr>(s: &str) -> Result<T, String> {
   |                            ^^^^^^^ required by this bound in `parse_or_default`

error[E0277]: the trait bound `!: FromStr` is not satisfied
  --> src/lib.rs:60:9
   |
60 |         parse_or_default(s)?;
   |         ^^^^^^^^^^^^^^^^^^^ the trait `FromStr` is not implemented for `!`
   |
   = help: the following other types implement trait `FromStr`:
             ByteString
             CString
             IpAddr
             Ipv4Addr
             Ipv6Addr
             NonZero<i128>
             NonZero<i16>
             NonZero<i32>
           and 32 others
note: required by a bound in `parse_or_default`
  --> src/lib.rs:49:38
   |
49 | pub fn parse_or_default<T: Default + std::str::FromStr>(s: &str) -> Result<T, String> {
   |                                      ^^^^^^^^^^^^^^^^^ required by this bound in `parse_or_default`

error[E0133]: call to unsafe function `set_var` is unsafe and requires unsafe block
  --> src/lib.rs:39:5
   |
39 |     env::set_var("APP_MODE", mode);
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ call to unsafe function
   |
   = note: consult the function's documentation for information on how to avoid undefined behavior

Some errors have detailed explanations: E0133, E0277.
For more information about an error, try `rustc --explain E0133`.
error: could not compile `edition-2024-unsafe` (lib) due to 5 previous errors
```
