# Normalise text without copying it

Finish the functions in `src/lib.rs`. Each returns a `Cow<str>` that must be
`Cow::Borrowed` (pointing at the input itself) when the input is already in
the right form, and allocate only when something actually changes. Standard
library only, no `unsafe`.

- `collapse_spaces(s)`: removes leading and trailing whitespace and turns
  every run of whitespace inside the text into a single ASCII space.
  Whitespace means `char::is_whitespace`.
- `escape_html(s)`: replaces `&`, `<`, `>`, `"` and `'` with `&amp;`, `&lt;`,
  `&gt;`, `&quot;` and `&#39;`.
- `normalize_path(p)`: turns every `\` into `/`, collapses repeated `/` into
  one, and removes a trailing `/` unless the whole path is `/`.
- `clean(s)`: `collapse_spaces` then `escape_html`. Borrowed only if neither
  step changed anything.
- `clean_all(lines)`: `clean` on every line of a slice, keeping each result
  borrowed from the slice where possible.
