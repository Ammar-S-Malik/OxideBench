# Make the config parser compile

`src/lib.rs` is a tiny `key = value` config parser whose types borrow from
the config text instead of copying it. It doesn't compile. Make it compile and
keep the documented behaviour. Keep every public name, field, parameter and
return type; you may add or change lifetime parameters and annotations.

- `Lines` yields the meaningful lines of a text: trimmed, skipping blank lines
  and lines starting with `#`. The `&str`s it yields borrow from the text, not
  from the iterator, so they can be kept after the iterator is gone.
- `parse_entry(line)` splits on the first `=` and trims both sides; `None`
  when there is no `=`. The `Entry` borrows from `line`.
- `longer(a, b)` returns the longer string, or `a` on a tie.
- `Config::entries()` yields every entry in order, skipping lines without
  `=`. `get(key)` returns the value of the last entry with that key; the
  result borrows the config, not `key`. `get_or(key, default)` returns that
  value or `default`.

Don't copy strings into owned `String`s to avoid lifetimes, and don't use
`unsafe`. Standard library only. More errors may show up once these are
fixed.

The compiler says:

```text
error[E0106]: missing lifetime specifier
 --> src/lib.rs:6:14
  |
6 |     pub key: &str,
  |              ^ expected named lifetime parameter
  |
help: consider introducing a named lifetime parameter
  |
5 ~ pub struct Entry<'a> {
6 ~     pub key: &'a str,
  |

error[E0106]: missing lifetime specifier
 --> src/lib.rs:7:16
  |
7 |     pub value: &str,
  |                ^ expected named lifetime parameter
  |
help: consider introducing a named lifetime parameter
  |
5 ~ pub struct Entry<'a> {
6 |     pub key: &str,
7 ~     pub value: &'a str,
  |

error[E0106]: missing lifetime specifier
  --> src/lib.rs:13:11
   |
13 |     rest: &str,
   |           ^ expected named lifetime parameter
   |
help: consider introducing a named lifetime parameter
   |
12 ~ pub struct Lines<'a> {
13 ~     rest: &'a str,
   |

error: associated type `Iterator::Item` is declared without lifetime parameters, so using a borrowed type for them requires that lifetime to come from the implemented type
  --> src/lib.rs:24:17
   |
24 |     type Item = &str;
   |                 ^
   |
note: you can't create an `Iterator` that borrows each `Item` from itself, but you can instead create a new type that borrows your existing type and implement `Iterator` for that new type
  --> src/lib.rs:23:19
   |
23 | impl Iterator for Lines {
   |                   ^^^^^

error[E0106]: missing lifetime specifier
  --> src/lib.rs:51:36
   |
51 | pub fn longer(a: &str, b: &str) -> &str {
   |                  ----     ----     ^ expected named lifetime parameter
   |
   = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `a` or `b`
help: consider introducing a named lifetime parameter
   |
51 | pub fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
   |              ++++     ++          ++          ++

error: lifetime may not live long enough
  --> src/lib.rs:83:9
   |
82 |     pub fn get_or(&self, key: &str, default: &str) -> &str {
   |                   -                          - let's call the lifetime of this reference `'1`
   |                   |
   |                   let's call the lifetime of this reference `'2`
83 |         self.get(key).unwrap_or(default)
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ method was supposed to return data with lifetime `'2` but it is returning data with lifetime `'1`
   |
help: consider introducing a named lifetime parameter and update trait if needed
   |
82 |     pub fn get_or<'a>(&self, key: &str, default: &'a str) -> &'a str {
   |                  ++++                             ++          ++

For more information about this error, try `rustc --explain E0106`.
error: could not compile `config-lifetimes` (lib) due to 6 previous errors
```
