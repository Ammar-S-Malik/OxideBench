//! A word index over the lines of a text, borrowing everything from it.

use std::collections::{BTreeMap, BTreeSet};

/// Splits a line into words: maximal runs of alphanumeric characters.
pub fn words_of(line: &str) -> impl Iterator<Item = &str> {
    line.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
}

/// A section: a `# title` line and the lines up to the next title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section<'a> {
    pub title: &'a str,
    pub body: Vec<&'a str>,
}

pub struct LineIndex<'a> {
    lines: Vec<&'a str>,
    words: BTreeMap<&'a str, Vec<usize>>,
}

impl<'a> LineIndex<'a> {
    #[must_use]
    pub fn new(text: &'a str) -> Self {
        let lines: Vec<&'a str> = text.lines().collect();
        let mut words: BTreeMap<&'a str, Vec<usize>> = BTreeMap::new();
        for (n, line) in lines.iter().enumerate() {
            for w in words_of(line) {
                let at = words.entry(w).or_default();
                if at.last() != Some(&n) {
                    at.push(n);
                }
            }
        }
        Self { lines, words }
    }

    #[must_use]
    pub fn line(&self, n: usize) -> Option<&'a str> {
        self.lines.get(n).copied()
    }

    /// Lines containing `word` as a whole word, in order, each once.
    #[must_use]
    pub fn lines_with(&self, word: &str) -> Vec<&'a str> {
        self.words
            .get(word)
            .map_or_else(Vec::new, |ns| ns.iter().map(|&n| self.lines[n]).collect())
    }

    #[must_use]
    pub fn first_with(&self, word: &str) -> Option<&'a str> {
        let n = *self.words.get(word)?.first()?;
        Some(self.lines[n])
    }

    /// Every distinct word, sorted.
    #[must_use]
    pub fn words(&self) -> Vec<&'a str> {
        self.words.keys().copied().collect()
    }

    /// The longest line; the first one on ties.
    #[must_use]
    pub fn longest_line(&self) -> Option<&'a str> {
        self.lines
            .iter()
            .copied()
            .reduce(|best, l| if l.len() > best.len() { l } else { best })
    }

    /// The section whose title (after `# `) equals `title`.
    #[must_use]
    pub fn section(&self, title: &str) -> Option<Section<'a>> {
        let start = self
            .lines
            .iter()
            .position(|l| l.strip_prefix("# ") == Some(title))?;
        let body = self.lines[start + 1..]
            .iter()
            .copied()
            .take_while(|l| !l.starts_with("# "))
            .collect();
        Some(Section {
            title: &self.lines[start][2..],
            body,
        })
    }
}

/// The longest word that appears in both indexes, taken from `a`'s text;
/// the alphabetically first one on ties.
#[must_use]
pub fn longest_common_word<'a>(a: &LineIndex<'a>, b: &LineIndex<'_>) -> Option<&'a str> {
    a.words
        .keys()
        .copied()
        .filter(|w| b.words.contains_key(w))
        .reduce(|best, w| if w.len() > best.len() { w } else { best })
}

/// Lines of `a` and `b`, interleaved (`a` first), skipping exact repeats of
/// any line already taken.
#[must_use]
pub fn interleave<'a>(a: &'a str, b: &'a str) -> Vec<&'a str> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    let mut la = a.lines();
    let mut lb = b.lines();
    loop {
        let (x, y) = (la.next(), lb.next());
        if x.is_none() && y.is_none() {
            return out;
        }
        for l in [x, y].into_iter().flatten() {
            if seen.insert(l) {
                out.push(l);
            }
        }
    }
}
