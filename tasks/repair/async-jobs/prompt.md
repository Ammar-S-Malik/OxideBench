# Make the async job runner compile

`src/lib.rs` runs named async jobs on tokio and caches their results, but it
doesn't compile. Make it compile and work as described. Keep every public
name and signature, except that you may add trait bounds and lifetimes.
Use tokio and the standard library; no `unsafe`.

- `register(name, f)` stores an async handler; `f(input)` returns a future
  resolving to `Result<u64, String>`. Handlers may capture shared state.
- `run(name, input)` returns the cached result for that name and input if
  there is one; otherwise it records `name(input)` in `runs()`, runs the
  handler, caches its result (errors too) and returns it. Unknown names give
  `Err("no handler: <name>")` and nothing is cached or recorded. The future
  `run` returns must be `Send`, and the cache must not be locked while a
  handler runs, so other jobs can use it in the meantime.
- `run_all(jobs)` spawns every job on its own tokio task so they run at the
  same time, and returns the results in the order given.
- `Runner` is `Clone`; clones share the cache and the run log.
- `clear_cache` drops every cached result.

The compiler says:

```text
error: future cannot be sent between threads safely
   --> src/lib.rs:61:35
    |
 61 |             .map(|&(name, input)| tokio::spawn(async move { self.run(name, input).await }))
    |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ future created by async block is not `Send`
    |
    = help: within `{async block@src/lib.rs:61:48: 61:58}`, the trait `Send` is not implemented for `std::sync::MutexGuard<'_, HashMap<(String, u64), Result<u64, String>>>`
note: future is not `Send` as this value is used across an await
   --> src/lib.rs:48:37
    |
 40 |         let mut cache = self.cache.lock().unwrap();
    |             --------- has type `std::sync::MutexGuard<'_, HashMap<(String, u64), Result<u64, String>>>` which is not `Send`
...
 48 |         let result = handler(input).await;
    |                                     ^^^^^ await occurs here, with `mut cache` maybe used later
note: required by a bound in `tokio::spawn`
   --> C:/Users/am001/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.2/src/task/spawn.rs:176:21
    |
174 |     pub fn spawn<F>(future: F) -> JoinHandle<F::Output>
175 |     where
176 |         F: Future + Send + 'static,
    |                     ^^^^ required by this bound in `spawn`

error: future cannot be sent between threads safely
   --> src/lib.rs:61:35
    |
 61 |             .map(|&(name, input)| tokio::spawn(async move { self.run(name, input).await }))
    |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ future created by async block is not `Send`
    |
    = help: the trait `Sync` is not implemented for `dyn Fn(u64) -> Pin<Box<dyn Future<Output = Result<u64, String>>>>`
note: future is not `Send` as this value is used across an await
   --> src/lib.rs:48:37
    |
 44 |         let Some(handler) = self.handlers.get(name).cloned() else {
    |                  ------- has type `Arc<dyn Fn(u64) -> Pin<Box<dyn Future<Output = Result<u64, String>>>>>` which is not `Send`
...
 48 |         let result = handler(input).await;
    |                                     ^^^^^ await occurs here, with `handler` maybe used later
note: required by a bound in `tokio::spawn`
   --> C:/Users/am001/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.2/src/task/spawn.rs:176:21
    |
174 |     pub fn spawn<F>(future: F) -> JoinHandle<F::Output>
175 |     where
176 |         F: Future + Send + 'static,
    |                     ^^^^ required by this bound in `spawn`

error: future cannot be sent between threads safely
   --> src/lib.rs:61:35
    |
 61 |             .map(|&(name, input)| tokio::spawn(async move { self.run(name, input).await }))
    |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ future created by async block is not `Send`
    |
    = help: the trait `Send` is not implemented for `dyn Fn(u64) -> Pin<Box<dyn Future<Output = Result<u64, String>>>>`
note: future is not `Send` as this value is used across an await
   --> src/lib.rs:48:37
    |
 44 |         let Some(handler) = self.handlers.get(name).cloned() else {
    |                  ------- has type `Arc<dyn Fn(u64) -> Pin<Box<dyn Future<Output = Result<u64, String>>>>>` which is not `Send`
...
 48 |         let result = handler(input).await;
    |                                     ^^^^^ await occurs here, with `handler` maybe used later
note: required by a bound in `tokio::spawn`
   --> C:/Users/am001/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.2/src/task/spawn.rs:176:21
    |
174 |     pub fn spawn<F>(future: F) -> JoinHandle<F::Output>
175 |     where
176 |         F: Future + Send + 'static,
    |                     ^^^^ required by this bound in `spawn`

error: future cannot be sent between threads safely
   --> src/lib.rs:61:35
    |
 61 |             .map(|&(name, input)| tokio::spawn(async move { self.run(name, input).await }))
    |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ future created by async block is not `Send`
    |
    = help: the trait `Send` is not implemented for `dyn Future<Output = Result<u64, String>>`
note: future is not `Send` as it awaits another future which is not `Send`
   --> src/lib.rs:48:22
    |
 48 |         let result = handler(input).await;
    |                      ^^^^^^^^^^^^^^ await occurs here on type `Pin<Box<dyn Future<Output = Result<u64, String>>>>`, which is not `Send`
note: required by a bound in `tokio::spawn`
   --> C:/Users/am001/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.2/src/task/spawn.rs:176:21
    |
174 |     pub fn spawn<F>(future: F) -> JoinHandle<F::Output>
175 |     where
176 |         F: Future + Send + 'static,
    |                     ^^^^ required by this bound in `spawn`

error[E0310]: the parameter type `F` may not live long enough
  --> src/lib.rs:31:32
   |
31 |         let handler: Handler = Arc::new(move |input| Box::pin(f(input)));
   |                                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |                                |
   |                                the parameter type `F` must be valid for the static lifetime...
   |                                ...so that the type `F` will meet its required lifetime bounds
   |
help: consider adding an explicit lifetime bound
   |
28 |         F: Fn(u64) -> Fut + 'static,
   |                           +++++++++

error[E0310]: the parameter type `Fut` may not live long enough
  --> src/lib.rs:31:54
   |
31 |         let handler: Handler = Arc::new(move |input| Box::pin(f(input)));
   |                                                      ^^^^^^^^^^^^^^^^^^
   |                                                      |
   |                                                      the parameter type `Fut` must be valid for the static lifetime...
   |                                                      ...so that the type `Fut` will meet its required lifetime bounds
   |
help: consider adding an explicit lifetime bound
   |
29 |         Fut: Future<Output = JobResult> + 'static,
   |                                         +++++++++

For more information about this error, try `rustc --explain E0310`.
error: could not compile `async-jobs` (lib) due to 6 previous errors
```
