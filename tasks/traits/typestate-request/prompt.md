# A typestate request builder

`src/lib.rs` declares the types for an HTTP request builder whose type
parameters record what has been set: `Builder<M, U>`, where `M` is
`NoMethod` or a method type (`Get`, `Post`, `Put`, `Delete`) and `U` is
`NoUrl` or `Url`. Implement `Url::parse` and write the builder's methods and
`Display for Request`. Keep every type, field and trait as declared. Standard
library only, no `unsafe`.

The API to provide (each method takes the builder by value):

- `Builder::new()` gives a `Builder<NoMethod, NoUrl>`; `Builder::default()`
  is the same.
- On a builder with no method yet: `get()`, `post()`, `put()`, `delete()`,
  returning the builder with that method type and the same `U`.
- On a builder with no URL yet: `url(&str) -> Result<Builder<M, Url>, String>`,
  failing when `Url::parse` fails. Method and URL may be set in either order.
- On any builder: `header(name, value)` (kept in order, repeats allowed) and
  `query(key, value)` (kept in order; in both key and value, space, `&`, `=`
  and `%` are written as `%20`, `%26`, `%3D`, `%25`).
- Only when the method type implements `BodyMethod` (with or without a URL):
  `body(&str)`, replacing any earlier body.
- Only when the method type implements `Method` and the URL is set:
  `build() -> Request`. `method` is the method's `NAME`; `target` is the URL
  path followed by `?k=v&k2=v2` if there are query parameters.

`Url::parse` accepts `http://` or `https://`, then a host (with an optional
`:port`, kept as part of `host`), then an optional path starting with `/`
(default `/`). An empty host or one containing a space is an error, as is any
other scheme.

`Request` displays as HTTP/1.1 text, every line ending in `\r\n`: the request
line `METHOD target HTTP/1.1`, then `Host: host`, then each header as
`Name: value`, then `Content-Length: n` (body length in bytes) if there is a
body, then an empty line, then the body if any.
