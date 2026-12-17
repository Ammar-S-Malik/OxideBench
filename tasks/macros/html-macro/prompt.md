# An `html!` macro

Write `push_escaped` and the `html!` macro in `src/lib.rs`. `html!(...)` is
an expression of type `String` holding the rendered HTML. Use
`macro_rules!` only (exported with `#[macro_export]`); standard library
only, no `unsafe`. `push_escaped(out, value)` appends `value`'s `Display`
output with `&`, `<`, `>`, `"` and `'` replaced by `&amp;`, `&lt;`, `&gt;`,
`&quot;` and `&#39;`.

The markup is a sequence of nodes, rendered in order with no added
whitespace:

| Node | Renders |
|---|---|
| `"text"` or any literal, e.g. `42` | the literal's `Display` text, escaped |
| `(expr)` | the expression's `Display` text, escaped |
| `@raw(expr)` | the expression's `Display` text, not escaped |
| `tag { nodes }` | `<tag>`, the nodes, `</tag>` |
| `tag;` | `<tag>` (an element with no closing tag, like `br`) |
| `tag(name = expr, ...) { nodes }` or `tag(...);` | as above with attributes `<tag name="value" ...>`, each value's `Display` text escaped; a trailing comma and an empty `()` are allowed |
| `@for pat in (expr) { nodes }` | the nodes once per item, with `pat` bound |
| `@if (cond) { nodes }`, optionally followed by `@else { nodes }` | the nodes of the branch taken |

`tag` and attribute names are plain identifiers. `html!()` is an empty
string. Names the macro uses internally must not clash with the caller's
variables, and `html!` must work when called inside another `html!`'s
expressions and from other crates.
