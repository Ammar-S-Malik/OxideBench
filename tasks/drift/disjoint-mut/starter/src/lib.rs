use std::collections::HashMap;
use std::slice::GetDisjointMutError;

/// Moves `amount` from `balances[from]` to `balances[to]`.
///
/// # Errors
/// `OverlappingIndices` if `from == to`, `IndexOutOfBounds` if either index
/// is out of range. Nothing changes on error.
pub fn transfer(
    balances: &mut [i64],
    from: usize,
    to: usize,
    amount: i64,
) -> Result<(), GetDisjointMutError> {
    let _ = (balances, from, to, amount);
    todo!()
}

/// Rotates three entries: the value at `idx[0]` moves to `idx[1]`, `idx[1]`
/// to `idx[2]`, and `idx[2]` to `idx[0]`.
///
/// # Errors
/// As for [`transfer`]. Nothing changes on error.
pub fn rotate_three(items: &mut [String], idx: [usize; 3]) -> Result<(), GetDisjointMutError> {
    let _ = (items, idx);
    todo!()
}

/// Adds the score of `from` to `into` and sets `from` to zero. Returns
/// `false`, changing nothing, if either name is missing or both are the same.
pub fn merge_scores(scores: &mut HashMap<String, u32>, from: &str, into: &str) -> bool {
    let _ = (scores, from, into);
    todo!()
}

/// Views the bytes as pairs without copying; a trailing odd byte is left out.
#[must_use]
pub fn pairs(bytes: &[u8]) -> &[[u8; 2]] {
    let _ = bytes;
    todo!()
}

/// Sums the bytes as little-endian `u32` words (wrapping), and returns the
/// bytes left over after the last whole word.
#[must_use]
pub fn word_checksum(bytes: &[u8]) -> (u32, &[u8]) {
    let _ = bytes;
    todo!()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    pub name: String,
    pub deadline: u64,
}

/// Lazily removes and yields the jobs whose deadline is before `now`, in
/// order. Jobs not yet reached when the iterator is dropped stay in `jobs`.
pub fn take_expired(jobs: &mut Vec<Job>, now: u64) -> impl Iterator<Item = Job> + '_ {
    let _ = (jobs, now);
    std::iter::from_fn(|| todo!())
}

/// Removes every entry with a negative value and returns them sorted by key.
pub fn drain_negative(map: &mut HashMap<String, i64>) -> Vec<(String, i64)> {
    let _ = map;
    todo!()
}
