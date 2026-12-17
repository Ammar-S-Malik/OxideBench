# A small async executor

Implement the single-threaded executor in `src/lib.rs`. Standard library
only, no `unsafe`, no other crates. Keep every public name and signature;
replace the placeholder fields with your own. Spawned futures need not be
`Send`, but the `Waker`s you hand out may be cloned, sent to other threads
and woken there.

- `Executor::new()` (and `Default`) makes an executor. Clones are handles to
  the same executor, so a task can hold one and spawn more tasks.
- `spawn(future)` registers a task and schedules its first poll; it does not
  poll it yet. It returns a `JoinHandle`.
- `run_until_stalled()` repeatedly takes the task whose wake came first and
  polls it, until no task is scheduled, and returns the number of polls. A
  task woken several times before it is polled is polled once. Tasks that
  are scheduled while it runs (newly spawned, or woken) are run in the same
  call.
- `block_on(future)` polls `future` on the current thread whenever it is
  woken, runs scheduled tasks in between, and returns its output. When
  neither the future nor any task is ready, it must sleep (not busy-wait)
  until a waker fires, which may happen on another thread.
- `active()` counts tasks that have neither finished nor been aborted.
- `JoinHandle<T>` is a future resolving to `Some(output)` once the task
  finishes, or `None` if it was aborted first. `is_finished()` is true after
  either. Dropping a handle detaches the task, which keeps running.
- `abort()` drops the task's future at once (or, if the task is aborting
  itself while being polled, as soon as that poll returns) and never polls
  it again, and wakes anyone awaiting the handle. It does nothing to a task
  that already finished, whose output stays available.
- `yield_now()` returns `Pending` once, waking its own task first, so other
  scheduled tasks run before it continues.
