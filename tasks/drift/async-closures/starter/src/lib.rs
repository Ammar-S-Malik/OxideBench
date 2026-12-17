//! Small async helpers that need no runtime.

use std::future::Future;

/// Polls `fut` once. Returns its output if it is ready, otherwise `None`.
pub fn now_or_never<F: Future>(fut: F) -> Option<F::Output> {
    let _ = fut;
    todo!()
}

// TODO: `retry` and `map_all`, as described in the task.
