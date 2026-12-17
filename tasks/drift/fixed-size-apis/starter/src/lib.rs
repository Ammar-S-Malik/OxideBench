//! Small helpers over fixed-size arrays, byte headers and integers.

/// A parsed record header: `magic` (4 bytes), `version` (u16 little-endian)
/// and `len` (u32 little-endian), 10 bytes in all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub magic: [u8; 4],
    pub version: u16,
    pub len: u32,
}

/// Splits a header off the front of `bytes`, returning it and the rest.
#[must_use]
pub fn parse_header(bytes: &[u8]) -> Option<(Header, &[u8])> {
    let _ = bytes;
    todo!()
}

/// The last 4 bytes of `bytes` as a big-endian checksum.
#[must_use]
pub fn trailer(bytes: &[u8]) -> Option<u32> {
    let _ = bytes;
    todo!()
}

/// `N` empty buckets, then each value pushed into bucket `value % N`.
///
/// # Panics
/// If `N` is 0.
#[must_use]
pub fn bucketize<const N: usize>(values: &[u32]) -> [Vec<u32>; N] {
    let _ = values;
    todo!()
}

/// Swaps rows and columns.
#[must_use]
pub fn transpose<const R: usize, const C: usize>(m: [[i32; C]; R]) -> [[i32; R]; C] {
    let _ = m;
    todo!()
}

/// The rows' bytes as one slice, without copying.
#[must_use]
pub fn flatten_rows(rows: &[[u8; 3]]) -> &[u8] {
    let _ = rows;
    todo!()
}

/// Mutable access to the rows' bytes as one slice, without copying.
pub fn flatten_rows_mut(rows: &mut [[u8; 3]]) -> &mut [u8] {
    let _ = rows;
    todo!()
}

/// The exact integer square root (rounded down) of every value.
#[must_use]
pub fn isqrts(values: &[u64]) -> Vec<u64> {
    let _ = values;
    todo!()
}

/// The midpoint of `a` and `b`, rounded down, without overflow.
#[must_use]
pub fn midpoint(a: u64, b: u64) -> u64 {
    let _ = (a, b);
    todo!()
}

/// How many decimal digits `n` has (1 for 0).
#[must_use]
pub fn digits(n: u64) -> u32 {
    let _ = n;
    todo!()
}

/// The values of `pairs`, borrowed, in the same order.
#[must_use]
pub fn seconds<const N: usize>(pairs: &[(char, String); N]) -> [&str; N] {
    let _ = pairs;
    todo!()
}
