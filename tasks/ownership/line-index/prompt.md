# Lifetimes for a borrowing line index

`LineIndex<'a>` in `src/lib.rs` indexes the words of a text by line without
copying anything: every line and word it stores is a `&'a str` pointing into
the text. But its methods are declared so that what they return borrows from
the *index* instead of from the *text*, so callers can't drop the index (or
use a temporary one) and keep the results. Fix the signatures, and finish
the two unfinished functions. Standard library only, no `unsafe`, no extra
crates. Keep every public name, parameter list and behaviour; change only
lifetimes.

- `line`, `lines_with`, `first_with`, `words`, `longest_line` and `section`
  must return data that borrows from the text and stays usable after the
  index is dropped.
- `longest_common_word(a, b)` returns the longest word found in both
  indexes (whole-word, case-sensitive), taken from `a`'s text, choosing the
  alphabetically first on ties, or `None`. Its result must stay usable after
  `b`, and the text `b` was built from, are dropped.
- `interleave(a, b)` returns the lines of `a` and `b` alternately, starting
  with `a` and continuing with the longer one when the other runs out,
  skipping any line equal to one already returned.

All results must point into the original texts; nothing may be copied into
new `String`s.
