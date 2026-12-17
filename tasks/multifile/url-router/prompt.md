# Fix the URL router

This crate routes HTTP requests by method and path. It is split across
`src/lib.rs`, `src/pattern.rs`, `src/params.rs` and `src/router.rs`. Users
have reported the bugs below. Find and fix them, wherever they are. Keep
every public name and signature.

**Bug reports**

1. "A pattern like `/files/*path/edit` is accepted, but a wildcard has to be
   the last segment."
2. "`%2F` in a path is decoded, but `%2f` is left alone."
3. "`/files/a%2Fb` should match `/files/:name` with `name` = `a/b`, but the
   router says not found."
4. "`/users/me` goes to the `/users/:id` route instead of the `/users/me`
   route."
5. "`/users/` should behave exactly like `/users`."
6. "`/static/*path` should also match `/static` itself, with `path` empty."
7. "The list of allowed methods in a 405 repeats methods and is in a random
   order."

**How it is supposed to work**

- `split_path` drops one leading and one trailing `/`, then splits on `/`.
  `/` and the empty string give no segments.
- `Pattern::parse` requires a leading `/`. Each segment is static text,
  `:name` (one segment) or `*name` (the rest of the path, possibly nothing),
  and a wildcard may only be last. Names must be non-empty and unique.
- `percent_decode` turns `%XX` (hex digits in either case) into that byte; a
  `%` not followed by two hex digits stays as is, and invalid UTF-8 becomes
  U+FFFD.
- `Router::add` stores routes; methods are case-insensitive (stored in upper
  case). Adding the same method and pattern again (trailing slash ignored)
  is a `Duplicate` error.
- `Router::lookup` splits the raw path into segments first, then decodes
  each captured value, so an encoded `/` stays inside one segment. A wildcard
  captures the decoded remaining segments joined by `/`. Among matching
  routes, the most specific wins: compare segment by segment, where static
  beats `:param`, which beats `*wildcard`. If routes match the path but none
  has the method, the result is `MethodNotAllowed` with their methods sorted
  and without repeats; if none matches the path, `NotFound`.
