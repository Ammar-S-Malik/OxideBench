# Handlers that take extractor arguments

`src/lib.rs` is the start of a tiny web-framework core. Requests are routed
by exact path to handlers, and a handler is any plain function or closure
whose arguments are *extractors* (types implementing `FromRequest`) and whose
return value implements `IntoResponse`. Finish it. Standard library only, no
`unsafe`, no extra crates. Keep every existing public item and signature.

1. Implement `Handler<Args>` for every `Fn` (function or closure) that takes
   0, 1, 2, 3 or 4 arguments, each of any type implementing `FromRequest`,
   and returns any type implementing `IntoResponse`; the function must also
   be `Send + Sync + 'static`. `call` builds the arguments from the request
   left to right. If one is rejected, the response is that `Rejection`'s
   status and message, and the later extractors and the function are not
   run. Otherwise it returns the function's result as a response. Extractor
   types defined in other crates must work too.
2. Add `IntoResponse` for:
   - `()`: status 204, empty body.
   - `(u16, String)` and `(u16, &'static str)`: that status and body.
   - `Result<T, E>` where both `T` and `E` implement it.
3. Finish `Router`: `route(path, handler)` registers a handler for an exact
   path (registering the same path again replaces the old handler), and
   `handle(req)` calls the handler for `req.path`, or returns status 404 if
   there is none. `Router` must be `Send + Sync`.
