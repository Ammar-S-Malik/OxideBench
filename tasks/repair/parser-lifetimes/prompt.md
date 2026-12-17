# Make the INI parser compile

`src/lib.rs` is a zero-copy INI parser: every string it hands out should
be a slice of the input text, valid for as long as the text, even after the
`Ini` value itself is gone. Its author left out the lifetimes, and it
doesn't compile. Make it compile and work. Keep every public name, field and
parameter list; you may add lifetime parameters to types and functions and
change the lifetimes in signatures. Standard library only, no `unsafe`, and
don't copy strings into owned `String`s.

- `Lines` yields `(line number from 1, line)` without the `\n` or `\r\n`.
- `strip_comment` returns the part of the line before any `;` or `#`,
  trimmed, as a slice of its argument.
- `Ini::get`, `keys`, `longest_value` and the strings in each `Section`
  borrow from the parsed text, not from the `Ini`. `get_or(section, key,
  default)` returns either the found value or `default`, valid for as long
  as both are.
- `changes(base, over)` returns the `(section, key, value)` triples of
  `over` whose value differs from `base`'s (or that `base` lacks). The
  triples borrow from `over`'s text only, so they stay usable after `base`
  and its text are gone.

The compiler says:

```text
error[E0106]: missing lifetime specifier
 --> src/lib.rs:5:18
  |
5 |     rest: Option<&str>,
  |                  ^ expected named lifetime parameter
  |
help: consider introducing a named lifetime parameter
  |
4 ~ pub struct Lines<'a> {
5 ~     rest: Option<&'a str>,
  |

error: associated type `Iterator::Item` is declared without lifetime parameters, so using a borrowed type for them requires that lifetime to come from the implemented type
  --> src/lib.rs:20:25
   |
20 |     type Item = (usize, &str);
   |                         ^
   |
note: you can't create an `Iterator` that borrows each `Item` from itself, but you can instead create a new type that borrows your existing type and implement `Iterator` for that new type
  --> src/lib.rs:19:19
   |
19 | impl Iterator for Lines {
   |                   ^^^^^

error[E0106]: missing lifetime specifier
  --> src/lib.rs:44:15
   |
44 |     pub name: &str,
   |               ^ expected named lifetime parameter
   |
help: consider introducing a named lifetime parameter
   |
43 ~ pub struct Section<'a> {
44 ~     pub name: &'a str,
   |

error[E0106]: missing lifetime specifier
  --> src/lib.rs:45:23
   |
45 |     pub entries: Vec<(&str, &str)>,
   |                       ^ expected named lifetime parameter
   |
help: consider introducing a named lifetime parameter
   |
43 ~ pub struct Section<'a> {
44 |     pub name: &str,
45 ~     pub entries: Vec<(&'a str, &str)>,
   |

error[E0106]: missing lifetime specifier
  --> src/lib.rs:45:29
   |
45 |     pub entries: Vec<(&str, &str)>,
   |                             ^ expected named lifetime parameter
   |
help: consider introducing a named lifetime parameter
   |
43 ~ pub struct Section<'a> {
44 |     pub name: &str,
45 ~     pub entries: Vec<(&str, &'a str)>,
   |

error[E0106]: missing lifetime specifiers
   --> src/lib.rs:148:48
    |
148 | pub fn changes(base: &Ini, over: &Ini) -> Vec<(&str, &str, &str)> {
    |                      ----        ----          ^     ^     ^ expected named lifetime parameter
    |                                                |     |
    |                                                |     expected named lifetime parameter
    |                                                expected named lifetime parameter
    |
    = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `base` or `over`
help: consider introducing a named lifetime parameter
    |
148 | pub fn changes<'a>(base: &'a Ini, over: &'a Ini) -> Vec<(&'a str, &'a str, &'a str)> {
    |               ++++        ++             ++               ++       ++       ++

error[E0515]: cannot return value referencing local variable `owned`
  --> src/lib.rs:39:5
   |
39 |     owned[..end].trim()
   |     -----^^^^^^^^^^^^^^
   |     |
   |     returns a value referencing data owned by the current function
   |     `owned` is borrowed here

error: lifetime may not live long enough
   --> src/lib.rs:125:9
    |
124 |     pub fn get_or(&self, section: &str, key: &str, default: &str) -> &str {
    |                   -                                         - let's call the lifetime of this reference `'1`
    |                   |
    |                   let's call the lifetime of this reference `'2`
125 |         self.get(section, key).unwrap_or(default)
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ method was supposed to return data with lifetime `'2` but it is returning data with lifetime `'1`
    |
help: consider introducing a named lifetime parameter and update trait if needed
    |
124 |     pub fn get_or<'a>(&self, section: &str, key: &str, default: &'a str) -> &'a str {
    |                  ++++                                            ++          ++

Some errors have detailed explanations: E0106, E0515.
For more information about an error, try `rustc --explain E0106`.
error: could not compile `parser-lifetimes` (lib) due to 8 previous errors
```
