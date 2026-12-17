# Fix the template engine

This crate renders text templates. It is split across `src/lib.rs`,
`src/lexer.rs`, `src/parser.rs`, `src/render.rs` and `src/value.rs`. Users
have reported the bugs below. Find and fix them, wherever they are. Keep every
public name and signature.

**Bug reports**

1. "Text after the last tag disappears: `Hi {{ name }}!` renders without the
   `!`."
2. "`{{ html }}` with `<b>` in it shows `&amp;lt;b&amp;gt;` in the page."
3. "`{% if tags %}` takes the `if` branch when `tags` is an empty list."
4. "Inside `{% for item in items %}`, `{{ item }}` prints the top-level
   `item` variable instead of the current element."
5. "`loop.index` starts at 0."
6. "`loop.last` is never true."
7. "`{{ tags | default(\"none\") }}` prints nothing for an empty list."

**How it is supposed to work**

- `lex` splits source into text, `{{ expr }}` and `{% tag %}` pieces (inner
  text trimmed) and drops `{# comments #}`. A `{` not followed by `{`, `%` or
  `#` is plain text. Neighbouring text is merged and empty text is never
  produced. A missing closing pair is `Unclosed(byte offset of the opening)`.
- `parse` understands `{{ path | filter | ... }}` (paths like `user.name`),
  `{% if path %}`, `{% if not path %}`, `{% else %}`, `{% for x in path %}`
  and `{% end %}`. Filters: `upper`, `lower`, `trim`, `len` (strings and
  lists), `raw`, `default("text")`, `join("sep")`.
- `render` looks variables up innermost scope first, so loop variables
  shadow outer ones; a missing variable is `Undefined(path)` unless
  `default` replaces it. `default` also replaces any false value. False
  values are `false`, `0`, `""` and empty lists and maps; a missing variable
  in `if` counts as false. Output of `{{ }}` is HTML-escaped (`& < > " '`
  become `&amp; &lt; &gt; &quot; &#39;`) unless `raw` is used. Inside a loop,
  `loop.index` counts from 1, and `loop.first` and `loop.last` mark the
  first and last element.
