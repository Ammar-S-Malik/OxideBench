# Fix a publish/subscribe bus that doesn't compile

`src/lib.rs` is a small event bus: handlers subscribe to topics, messages
are published to them (optionally one thread per message), and every
message is logged. It doesn't compile. Make it compile and behave as its doc
comments say, keeping every public name and signature, except that you may
add lifetime parameters and bounds where the compiler needs them. Standard
library only, no `unsafe`, no extra crates.

- `publish_parallel` must still run each message on its own thread and
  return the replies in the order of `msgs`.
- Handlers may be closures that own their state; `prefixer`'s handler must
  stay usable after the string it was made from is dropped.
- `first_reply`'s result borrows from `replies` only.

The compiler says:

```text
error[E0106]: missing lifetime specifier
  --> src/lib.rs:85:64
   |
85 | pub fn first_reply(replies: &[String], needle: &str) -> Option<&str> {
   |                             ---------          ----            ^ expected named lifetime parameter
   |
   = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `replies` or `needle`
help: consider introducing a named lifetime parameter
   |
85 | pub fn first_reply<'a>(replies: &'a [String], needle: &'a str) -> Option<&'a str> {
   |                   ++++           ++                    ++                 ++

error[E0373]: closure may outlive the current function, but it borrows `prefix`, which is owned by the current function
  --> src/lib.rs:80:5
   |
80 |     |msg| Some(format!("{prefix}{msg}"))
   |     ^^^^^                ------ `prefix` is borrowed here
   |     |
   |     may outlive borrowed value `prefix`
   |
note: closure is returned here
  --> src/lib.rs:80:5
   |
80 |     |msg| Some(format!("{prefix}{msg}"))
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: to force the closure to take ownership of `prefix` (and any other referenced variables), use the `move` keyword
   |
80 |     move |msg| Some(format!("{prefix}{msg}"))
   |     ++++

error: lifetime may not live long enough
  --> src/lib.rs:80:5
   |
79 | pub fn prefixer(prefix: &str) -> impl Fn(&str) -> Option<String> + Send + Sync + 'static {
   |                         - let's call the lifetime of this reference `'1`
80 |     |msg| Some(format!("{prefix}{msg}"))
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ returning this value requires that `'1` must outlive `'static`
   |
help: consider changing `impl (for<'a> Fn(&'a str) -> Option<String>) + Send + Sync + 'static`'s explicit `'static` bound to the lifetime of argument `prefix`
   |
79 - pub fn prefixer(prefix: &str) -> impl Fn(&str) -> Option<String> + Send + Sync + 'static {
79 + pub fn prefixer(prefix: &str) -> impl Fn(&str) -> Option<String> + Send + Sync + '_ {
   |
help: alternatively, add an explicit `'static` bound to this reference
   |
79 | pub fn prefixer(prefix: &'static str) -> impl Fn(&str) -> Option<String> + Send + Sync + 'static {
   |                          +++++++
help: consider adding 'move' keyword before the nested closure
   |
80 |     move |msg| Some(format!("{prefix}{msg}"))
   |     ++++

error[E0310]: the parameter type `F` may not live long enough
  --> src/lib.rs:31:19
   |
31 |             .push(Box::new(f));
   |                   ^^^^^^^^^^^
   |                   |
   |                   the parameter type `F` must be valid for the static lifetime...
   |                   ...so that the type `F` will meet its required lifetime bounds
   |
help: consider adding an explicit lifetime bound
   |
26 |         F: Fn(&str) -> Option<String> + Send + Sync + 'static,
   |                                                     +++++++++

error[E0521]: borrowed data escapes outside of method
  --> src/lib.rs:69:24
   |
66 |     pub fn publish_parallel(&self, topic: &str, msgs: &[&str]) -> Vec<Vec<String>> {
   |                             -----
   |                             |
   |                             `self` is only valid in the method body
   |                             let's call the lifetime of this reference `'1`
...
69 |             .map(|msg| thread::spawn(move || self.publish(topic, msg)))
   |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |                        |
   |                        `self` escapes the method body here
   |                        argument requires that `'1` must outlive `'static`
   |
note: `'static` lifetime requirement from `spawn` introduced here
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/functions.rs:125:0
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/functions.rs:128:14
   |
   = note: lifetime requirement introduced here
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/functions.rs:129:14
   |
   = note: lifetime requirement introduced here

error[E0521]: borrowed data escapes outside of method
  --> src/lib.rs:69:24
   |
66 |     pub fn publish_parallel(&self, topic: &str, msgs: &[&str]) -> Vec<Vec<String>> {
   |                                    -----  - let's call the lifetime of this reference `'2`
   |                                    |
   |                                    `topic` is only valid in the method body
...
69 |             .map(|msg| thread::spawn(move || self.publish(topic, msg)))
   |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |                        |
   |                        `topic` escapes the method body here
   |                        argument requires that `'2` must outlive `'static`
   |
note: `'static` lifetime requirement from `spawn` introduced here
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/functions.rs:125:0
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/functions.rs:128:14
   |
   = note: lifetime requirement introduced here
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/functions.rs:129:14
   |
   = note: lifetime requirement introduced here

error[E0521]: borrowed data escapes outside of method
  --> src/lib.rs:69:24
   |
66 |     pub fn publish_parallel(&self, topic: &str, msgs: &[&str]) -> Vec<Vec<String>> {
   |                                                 ----  - let's call the lifetime of this reference `'3`
   |                                                 |
   |                                                 `msgs` is only valid in the method body
...
69 |             .map(|msg| thread::spawn(move || self.publish(topic, msg)))
   |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |                        |
   |                        `msgs` escapes the method body here
   |                        argument requires that `'3` must outlive `'static`
   |
note: `'static` lifetime requirement from `spawn` introduced here
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/functions.rs:125:0
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/functions.rs:128:14
   |
   = note: lifetime requirement introduced here
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/functions.rs:129:14
   |
   = note: lifetime requirement introduced here

error[E0521]: borrowed data escapes outside of method
  --> src/lib.rs:69:24
   |
66 |     pub fn publish_parallel(&self, topic: &str, msgs: &[&str]) -> Vec<Vec<String>> {
   |                                                 ----    - let's call the lifetime of this reference `'4`
   |                                                 |
   |                                                 `msgs` is only valid in the method body
...
69 |             .map(|msg| thread::spawn(move || self.publish(topic, msg)))
   |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |                        |
   |                        `msgs` escapes the method body here
   |                        argument requires that `'4` must outlive `'static`
   |
note: `'static` lifetime requirement from `spawn` introduced here
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/functions.rs:125:0
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/functions.rs:128:14
   |
   = note: lifetime requirement introduced here
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/functions.rs:129:14
   |
   = note: lifetime requirement introduced here

error[E0716]: temporary value dropped while borrowed
  --> src/lib.rs:96:19
   |
96 |     let entries = bus.log().iter();
   |                   ^^^^^^^^^       - temporary value is freed at the end of this statement
   |                   |
   |                   creates a temporary value which is freed while still in use
97 |     for (i, entry) in entries.enumerate() {
   |                       ------- borrow later used here
   |
help: consider consuming the `Vec<String>` when turning it into an `Iterator`
   |
96 |     let entries = bus.log().into_iter();
   |                             +++++
help: consider using a `let` binding to create a longer lived value
   |
96 ~     let binding = bus.log();
97 ~     let entries = binding.iter();
   |

Some errors have detailed explanations: E0106, E0310, E0373, E0521, E0716.
For more information about an error, try `rustc --explain E0106`.
error: could not compile `event-bus` (lib) due to 9 previous errors
```
