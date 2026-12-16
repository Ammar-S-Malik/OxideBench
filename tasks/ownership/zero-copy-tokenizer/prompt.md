# Zero-copy tokenizer

Implement `tokenize` in `src/lib.rs`. It splits a source string into tokens that
**borrow from the input**: identifiers, numbers and string contents must be
slices of `input`, not newly allocated strings.

```rust
pub enum Token<'a> { Ident(&'a str), Number(&'a str), Str(&'a str), Punct(char) }
pub struct TokenizeError { pub offset: usize }
pub fn tokenize(input: &str) -> Result<Vec<Token<'_>>, TokenizeError>;
```

Rules, applied left to right:

- Whitespace (`char::is_whitespace`) separates tokens and is skipped.
- **Ident:** starts with an alphabetic character (`char::is_alphabetic`) or `_`,
  then continues with alphanumeric characters or `_`. Unicode letters count.
- **Number:** one or more ASCII digits, optionally followed by `.` and one or
  more ASCII digits (`3.14`). A `.` not followed by a digit is not part of the
  number: `1.` is `Number("1")` then `Punct('.')`, and `1.5.2` is
  `Number("1.5")`, `Punct('.')`, `Number("2")`.
- **Str:** text between double quotes. A backslash escapes the next character,
  so `\"` does not end the string. Escapes are **not** processed: the token
  holds the raw text between the quotes.
- **Punct:** any other single character.
- An unterminated string returns `Err(TokenizeError { offset })`, where `offset`
  is the byte offset of its opening quote.

Keep the existing type definitions and the function signature. Use only the
standard library and no `unsafe`.
