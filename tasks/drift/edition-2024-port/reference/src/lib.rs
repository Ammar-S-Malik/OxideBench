//! Small helpers for a word game, just moved from edition 2021 to 2024.

/// Lengths of the words. The lengths are collected first, so the iterator
/// owns its data and does not borrow `words`.
pub fn word_lengths(words: &[String]) -> impl Iterator<Item = usize> + use<> {
    let lens: Vec<usize> = words.iter().map(String::len).collect();
    lens.into_iter()
}

/// Total length of the words; empties `words` for reuse.
pub fn drain_total(words: &mut Vec<String>) -> usize {
    let lens = word_lengths(words);
    words.clear();
    lens.sum()
}

/// A small deterministic pseudo-random generator (xorshift64*).
pub struct Rng {
    state: u64,
}

impl Rng {
    /// A seed of 0 is replaced with a fixed non-zero seed.
    #[must_use]
    pub fn new(seed: u64) -> Rng {
        Rng {
            state: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        }
    }

    /// The next value.
    pub fn r#gen(&mut self) -> u64 {
        self.state ^= self.state >> 12;
        self.state ^= self.state << 25;
        self.state ^= self.state >> 27;
        self.state.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// A value in `0..n`. Panics if `n` is 0.
    pub fn below(&mut self, n: u64) -> u64 {
        self.r#gen() % n
    }
}

/// Sum of the scores, consuming the box.
#[must_use]
pub fn total_score(scores: Box<[u32]>) -> u64 {
    let mut sum = 0;
    for s in scores {
        sum += u64::from(s);
    }
    sum
}

/// Names the kind of tokens it is given: `describe!(_)` is `"wildcard"`,
/// `describe!(const { 1 + 1 })` is `"const block"`, and any other expression is
/// `"expression"`.
#[macro_export]
macro_rules! describe {
    (_) => {
        "wildcard"
    };
    (const $b:block) => {
        "const block"
    };
    ($e:expr) => {
        "expression"
    };
}
