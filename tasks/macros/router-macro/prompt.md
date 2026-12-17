# A `router!` macro

`src/lib.rs` provides `Seg` (one segment of a route pattern) and `Params`
(captured values). Implement `match_segments`, and write the
`macro_rules!` macro `router!`, exported with `#[macro_export]`. No proc
macros, no external crates, no `unsafe`. The macro is used at module level,
may be used in several modules, and must work when only `router!` is in
scope (callers don't import `Seg`, `Params` or `match_segments`).

Input: two function names, then zero or more routes separated by commas
(trailing comma optional):

```rust
router! {
    fn dispatch;
    fn routes;
    GET / => index,
    GET / users / :id => show_user,
    GET / files / *path => file,
    GET / "v1.0" / status => handlers::status,
}
```

A route is a method (any identifier, compared case-sensitively), then a path
pattern, then `=>` and a handler path. A pattern is `/` alone (the root) or
one or more `/ segment`, where a segment is an identifier (literal text), a
string literal (literal text, for text that isn't an identifier), `:name`
(captures one path segment) or `*name` (captures the rest of the path, at
least one segment, joined with `/`; only used last). Handlers are functions
`fn(&Params) -> String`.

The macro generates two public functions with the given names:

- `fn dispatch(method: &str, path: &str) -> Option<String>`: tries the
  routes in order and calls the first one whose method equals `method` and
  whose pattern matches `path` (via `match_segments`), returning its result;
  `None` if no route matches.
- `fn routes() -> Vec<String>`: every route as `METHOD /pattern`, in order,
  written with `/` between segments and `:` / `*` before captures, e.g.
  `GET /users/:id`, `GET /files/*path`, `GET /v1.0/status`, `GET /`.

`match_segments(pattern, path)` splits `path` on `/` ignoring empty pieces,
and matches only if every pattern segment matches and no path segment is left
over (except under `Rest`). Captures go into `Params` in pattern order.
