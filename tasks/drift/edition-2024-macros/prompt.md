# Finish moving a crate to Rust 2024

This crate was written for Rust 2021 and has just been switched to
`edition = "2024"`. It no longer compiles, and some macros that still
compile now behave differently. Update `src/lib.rs` so it compiles under
2024 and behaves as each doc comment says. Keep the edition at 2024, keep
every public name and signature, and keep the macros' invocation syntax.
Standard library only, no `unsafe`.

What callers rely on:

- `shape!(_)` is `"placeholder"`, `shape!(const { ... })` is
  `"const block"`, and any other expression is `"expr"`.
- `labels!(a, _, b, ...)` turns each argument (a single token tree, such as
  a literal, a name or a parenthesised expression) into a `String` with
  `ToString`, skipping `_` arguments; a trailing comma is allowed and
  `labels!()` is empty.
- `pair!(name = value)` gives `("name", value)` for any expression.
- `total`, `long_words` and `indexed` work on the boxed slice's values.

The compiler says:

```text
error: missing fragment specifier
  --> src/lib.rs:36:20
   |
36 |     ($name:ident = $value) => {
   |                    ^^^^^^
   |
   = note: fragment specifiers must be provided
   = help: valid fragment specifiers are `ident`, `block`, `stmt`, `expr`, `pat`, `ty`, `lifetime`, `literal`, `path`, `meta`, `tt`, `item` and `vis`, along with `expr_2021` and `pat_param` for edition compatibility
help: try adding a specifier here
   |
36 |     ($name:ident = $value:spec) => {
   |                          +++++

error[E0614]: type `u32` cannot be dereferenced
  --> src/lib.rs:44:28
   |
44 |     xs.into_iter().map(|x| *x).sum()
   |                            ^^ can't be dereferenced

error[E0271]: expected `Filter<IntoIter<String>, {closure@lib.rs:52:17}>` to be an iterator that yields `&_`, but it yields `String`
  --> src/lib.rs:53:10
   |
53 |         .cloned()
   |          ^^^^^^ expected `&_`, found `String`
   |
   = note: expected reference `&_`
                 found struct `String`
note: the method call chain might not have had the expected associated types
  --> src/lib.rs:51:10
   |
50 |     words
   |     ----- this expression has type `Box<[String]>`
51 |         .into_iter()
   |          ^^^^^^^^^^^ `Iterator::Item` is `String` here
52 |         .filter(|w| w.len() > min)
   |          ------------------------- `Iterator::Item` remains `String` here
note: required by a bound in `cloned`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/iterator.rs:3565:4

error[E0599]: the method `collect` exists for struct `Cloned<Filter<std::vec::IntoIter<String>, {closure@src/lib.rs:52:17: 52:20}>>`, but its trait bounds were not satisfied
  --> src/lib.rs:54:10
   |
50 |     words
51 |         .into_iter()
52 |         .filter(|w| w.len() > min)
53 |         .cloned()
54 |         .collect()
   |          ^^^^^^^ method cannot be called due to unsatisfied trait bounds
   |
   = note: the following trait bounds were not satisfied:
           `<Filter<std::vec::IntoIter<String>, {closure@src/lib.rs:52:17: 52:20}> as Iterator>::Item = &_`
           which is required by `Cloned<Filter<std::vec::IntoIter<String>, {closure@src/lib.rs:52:17: 52:20}>>: Iterator`
           `Cloned<Filter<std::vec::IntoIter<String>, {closure@src/lib.rs:52:17: 52:20}>>: Iterator`
           which is required by `&mut Cloned<Filter<std::vec::IntoIter<String>, {closure@src/lib.rs:52:17: 52:20}>>: Iterator`

error[E0271]: expected `IntoIter<T>` to be an iterator that yields `&_`, but it yields `T`
  --> src/lib.rs:60:23
   |
59 | pub fn indexed<T: Clone>(items: Box<[T]>) -> Vec<(usize, T)> {
   |                - found this type parameter
60 |     items.into_iter().cloned().enumerate().collect()
   |                       ^^^^^^ expected `&_`, found type parameter `T`
   |
   = note:   expected reference `&_`
           found type parameter `T`
note: the method call chain might not have had the expected associated types
  --> src/lib.rs:60:11
   |
60 |     items.into_iter().cloned().enumerate().collect()
   |     ----- ^^^^^^^^^^^ `Iterator::Item` is `T` here
   |     |
   |     this expression has type `Box<[T]>`
note: required by a bound in `cloned`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/iterator.rs:3565:4

error[E0599]: the method `enumerate` exists for struct `Cloned<std::vec::IntoIter<T>>`, but its trait bounds were not satisfied
  --> src/lib.rs:60:32
   |
60 |     items.into_iter().cloned().enumerate().collect()
   |                                ^^^^^^^^^ method cannot be called on `Cloned<std::vec::IntoIter<T>>` due to unsatisfied trait bounds
   |
   = note: the following trait bounds were not satisfied:
           `<std::vec::IntoIter<T> as Iterator>::Item = &_`
           which is required by `Cloned<std::vec::IntoIter<T>>: Iterator`
           `Cloned<std::vec::IntoIter<T>>: Iterator`
           which is required by `&mut Cloned<std::vec::IntoIter<T>>: Iterator`

Some errors have detailed explanations: E0271, E0599, E0614.
For more information about an error, try `rustc --explain E0271`.
error: could not compile `edition-2024-macros` (lib) due to 6 previous errors
```
