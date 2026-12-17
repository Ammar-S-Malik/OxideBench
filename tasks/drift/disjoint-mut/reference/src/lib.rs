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
    let [a, b] = balances.get_disjoint_mut([from, to])?;
    *a -= amount;
    *b += amount;
    Ok(())
}

/// Rotates three entries: the value at `idx[0]` moves to `idx[1]`, `idx[1]`
/// to `idx[2]`, and `idx[2]` to `idx[0]`.
///
/// # Errors
/// As for [`transfer`]. Nothing changes on error.
pub fn rotate_three(items: &mut [String], idx: [usize; 3]) -> Result<(), GetDisjointMutError> {
    let [a, b, c] = items.get_disjoint_mut(idx)?;
    std::mem::swap(a, b);
    std::mem::swap(a, c);
    Ok(())
}

/// Adds the score of `from` to `into` and sets `from` to zero. Returns
/// `false`, changing nothing, if either name is missing or both are the same.
pub fn merge_scores(scores: &mut HashMap<String, u32>, from: &str, into: &str) -> bool {
    if from == into {
        return false;
    }
    match scores.get_disjoint_mut([from, into]) {
        [Some(f), Some(t)] => {
            *t += std::mem::take(f);
            true
        }
        _ => false,
    }
}

/// Views the bytes as pairs without copying; a trailing odd byte is left out.
#[must_use]
pub fn pairs(bytes: &[u8]) -> &[[u8; 2]] {
    bytes.as_chunks::<2>().0
}

/// Sums the bytes as little-endian `u32` words (wrapping), and returns the
/// bytes left over after the last whole word.
#[must_use]
pub fn word_checksum(bytes: &[u8]) -> (u32, &[u8]) {
    let (words, rest) = bytes.as_chunks::<4>();
    let sum = words
        .iter()
        .fold(0u32, |acc, w| acc.wrapping_add(u32::from_le_bytes(*w)));
    (sum, rest)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    pub name: String,
    pub deadline: u64,
}

/// Lazily removes and yields the jobs whose deadline is before `now`, in
/// order. Jobs not yet reached when the iterator is dropped stay in `jobs`.
pub fn take_expired(jobs: &mut Vec<Job>, now: u64) -> impl Iterator<Item = Job> + '_ {
    jobs.extract_if(.., move |j| j.deadline < now)
}

/// Removes every entry with a negative value and returns them sorted by key.
pub fn drain_negative(map: &mut HashMap<String, i64>) -> Vec<(String, i64)> {
    let mut out: Vec<_> = map.extract_if(|_, v| *v < 0).collect();
    out.sort();
    out
}
