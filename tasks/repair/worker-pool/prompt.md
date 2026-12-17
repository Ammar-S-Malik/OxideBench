# Make the thread pool compile

`src/lib.rs` has a fixed-size thread pool and two helpers that use threads,
but it doesn't compile. Make it compile and work as described below. Keep
every public name and signature, except that you may add trait bounds to the
generic parameter of `Pool::execute`. Standard library only, no `unsafe`, no
extra crates.

- `Pool::new(size)` starts `size` threads (panicking with a message
  containing `at least one thread` if `size` is 0) that take jobs from one
  shared queue. `execute` queues a job. `completed()` is the number of jobs
  that have finished.
- `join` and dropping the pool both wait for every queued job to finish and
  then stop the threads.
- `&Pool` can be shared between threads, and `Pool` is `Send`.
- `parallel_sum(data, threads)` splits `data` into at most `threads` chunks,
  sums each on its own thread, and adds the results. It must work on
  borrowed data, including data on the caller's stack.
- `word_counts(texts, pool)` counts lower-cased whitespace-separated words,
  one pool job per text, and returns once every job has finished.

More errors may show up once these are fixed. The compiler says:

```text
warning: unused import: `Mutex`
 --> src/lib.rs:7:22
  |
7 | use std::sync::{Arc, Mutex, mpsc};
  |                      ^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

error[E0277]: `std::sync::mpsc::Receiver<Box<(dyn FnOnce() + 'static)>>` cannot be shared between threads safely
  --> src/lib.rs:31:31
   |
31 |                   thread::spawn(move || {
   |  _________________-------------_^
   | |                 |
   | |                 required by a bound introduced by this call
32 | |                     loop {
33 | |                         let job = receiver.recv();
34 | |                         let Ok(job) = job else { break };
...  |
38 | |                 })
   | |_________________^ `std::sync::mpsc::Receiver<Box<(dyn FnOnce() + 'static)>>` cannot be shared between threads safely
   |
   = help: the trait `Sync` is not implemented for `std::sync::mpsc::Receiver<Box<(dyn FnOnce() + 'static)>>`
   = note: required for `Arc<std::sync::mpsc::Receiver<Box<(dyn FnOnce() + 'static)>>>` to implement `Send`
note: required because `receiver` is used within this closure
  --> src/lib.rs:33:35
   |
33 |                         let job = receiver.recv();
   |                                   ^^^^^^^^
note: required by a bound in `spawn`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/functions.rs:125:0

error[E0277]: `(dyn FnOnce() + 'static)` cannot be sent between threads safely
  --> src/lib.rs:31:31
   |
31 |                   thread::spawn(move || {
   |  _________________-------------_^
   | |                 |
   | |                 required by a bound introduced by this call
32 | |                     loop {
33 | |                         let job = receiver.recv();
34 | |                         let Ok(job) = job else { break };
...  |
38 | |                 })
   | |_________________^ `(dyn FnOnce() + 'static)` cannot be sent between threads safely
   |
   = help: the trait `Send` is not implemented for `(dyn FnOnce() + 'static)`
   = note: required for `std::ptr::Unique<(dyn FnOnce() + 'static)>` to implement `Send`
note: required because it appears within the type `Box<(dyn FnOnce() + 'static)>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/boxed.rs:243:11
   = note: required for `std::sync::mpsc::Receiver<Box<(dyn FnOnce() + 'static)>>` to implement `Send`
   = note: 1 redundant requirement hidden
   = note: required for `Arc<std::sync::mpsc::Receiver<Box<(dyn FnOnce() + 'static)>>>` to implement `Send`
note: required because `receiver` is used within this closure
  --> src/lib.rs:33:35
   |
33 |                         let job = receiver.recv();
   |                                   ^^^^^^^^
note: required by a bound in `spawn`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/functions.rs:125:0
help: use parentheses to call this trait object
   |
31 ~                 thread::spawn((move || {
32 |                     loop {
...
37 |                     }
38 ~                 })())
   |

error[E0599]: no method named `send` found for enum `Option<T>` in the current scope
  --> src/lib.rs:50:21
   |
50 |         self.sender.send(Box::new(f)).expect("workers are alive");
   |                     ^^^^ method not found in `Option<std::sync::mpsc::Sender<Box<(dyn FnOnce() + 'static)>>>`
   |
note: the method `send` exists on the type `std::sync::mpsc::Sender<Box<(dyn FnOnce() + 'static)>>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/sync/mpsc.rs:617:4
help: consider using `Option::expect` to unwrap the `std::sync::mpsc::Sender<Box<(dyn FnOnce() + 'static)>>` value, panicking if the value is an `Option::None`
   |
50 |         self.sender.expect("REASON").send(Box::new(f)).expect("workers are alive");
   |                    +++++++++++++++++

error[E0277]: `Rc<RefCell<HashMap<String, usize>>>` cannot be sent between threads safely
   --> src/lib.rs:106:22
    |
106 |           pool.execute(move || {
    |                ------- ^------
    |                |       |
    |  ______________|_______within this `{closure@src/lib.rs:106:22: 106:29}`
    | |              |
    | |              required by a bound introduced by this call
107 | |             let mut local: HashMap<String, usize> = HashMap::new();
108 | |             for w in text.split_whitespace() {
109 | |                 *local.entry(w.to_lowercase()).or_default() += 1;
...   |
116 | |             let _ = tx.send(());
117 | |         });
    | |_________^ `Rc<RefCell<HashMap<String, usize>>>` cannot be sent between threads safely
    |
    = help: within `{closure@src/lib.rs:106:22: 106:29}`, the trait `Send` is not implemented for `Rc<RefCell<HashMap<String, usize>>>`
note: required because `totals` is used within this closure
   --> src/lib.rs:111:25
    |
111 |             let mut t = totals.borrow_mut();
    |                         ^^^^^^
note: required by a bound in `Pool::execute`
   --> src/lib.rs:49:34
    |
 18 | impl Pool {
...
 49 |     pub fn execute<F: FnOnce() + Send>(&self, f: F) {
    |                                  ^^^^ required by this bound in `Pool::execute`

error[E0507]: cannot move out of `self.workers` which is behind a mutable reference
  --> src/lib.rs:66:18
   |
66 |         for w in self.workers {
   |                  ^^^^^^^^^^^^
   |                  |
   |                  `self.workers` moved due to this implicit call to `.into_iter()`
   |                  move occurs because `self.workers` has type `Vec<JoinHandle<()>>`, which does not implement the `Copy` trait
   |
note: the `for` loop is desugared into a call to `std::iter::IntoIterator::into_iter`, which takes ownership of the receiver `self`, which moves `self.workers`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/collect.rs:312:17
help: consider iterating over a slice of the `Vec<JoinHandle<()>>`'s content to avoid moving into the `for` loop
   |
66 |         for w in &self.workers {
   |                  +

error[E0521]: borrowed data escapes outside of function
  --> src/lib.rs:88:21
   |
83 | pub fn parallel_sum(data: &[u64], threads: usize) -> u64 {
   |                     ----  - let's call the lifetime of this reference `'1`
   |                     |
   |                     `data` is only valid in the function body
...
88 |         .map(|part| thread::spawn(move || part.iter().sum::<u64>()))
   |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |                     |
   |                     `data` escapes the function body here
   |                     argument requires that `'1` must outlive `'static`
   |
note: `'static` lifetime requirement from `spawn` introduced here
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/functions.rs:125:0
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/functions.rs:128:14
   |
   = note: lifetime requirement introduced here
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/functions.rs:129:14
   |
   = note: lifetime requirement introduced here

Some errors have detailed explanations: E0277, E0507, E0521, E0599.
For more information about an error, try `rustc --explain E0277`.
error: could not compile `worker-pool` (lib) due to 6 previous errors; 1 warning emitted
```
