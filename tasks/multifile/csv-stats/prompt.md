# Fix the CSV statistics

This crate computes summary statistics for one column of CSV text. It is split
across `src/parse.rs`, `src/stats.rs` and `src/lib.rs`. Users have reported
the bugs below. Find and fix them, wherever they are. Keep every public name
and signature.

**Bug reports**

1. "A quoted field like `"say ""hi"""` comes out wrong; it should be
   `say "hi"`."
2. "`a,b,` should split into three fields, the last one empty."
3. "The median of 1, 2, 3, 4 should be 2.5."
4. "Standard deviation should be the sample one, dividing by n − 1."
5. "Error line numbers are one too low."
6. "A header like `name, price` can't find the `price` column."

**How it is supposed to work**

- `split_line` splits on commas. A field starting with `"` is quoted: it runs
  to the next `"` that isn't doubled, may contain commas, and `""` inside it
  is one `"`. Text after the closing quote, up to the next comma, is kept as
  is. A missing closing quote is an `UnterminatedQuote` error. Unquoted
  fields keep their spaces. A trailing comma gives a trailing empty field,
  and an empty line is one empty field.
- `summarize` returns `None` for no values. Otherwise `count`, `min`, `max`,
  `mean`, `median` (the middle value, or the mean of the two middle values)
  and `stddev` (sample standard deviation, dividing by `count - 1`, and `0`
  for a single value).
- `column_stats(text, column)`: the first line is the header, and its names
  are matched after trimming spaces (`UnknownColumn` if none matches,
  `NoHeader` if `text` has no lines). Blank lines are skipped. A cell that is
  empty after trimming, or missing because the row is short, is skipped.
  Other cells are trimmed and parsed as `f64`, else `BadNumber { line, value }`
  with the trimmed text. A bad quote is `UnterminatedQuote { line }`. Line
  numbers count every line of the text, starting at 1 for the header.
