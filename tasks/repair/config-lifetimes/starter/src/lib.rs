//! A tiny `key = value` config format that borrows from its text.

/// One `key = value` line, borrowing from the config text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    pub key: &str,
    pub value: &str,
}

/// The meaningful lines of a text: trimmed, skipping blank lines and lines
/// starting with `#`.
pub struct Lines {
    rest: &str,
}

impl Lines {
    #[must_use]
    pub fn new(text: &str) -> Lines {
        Lines { rest: text }
    }
}

impl Iterator for Lines {
    type Item = &str;

    fn next(&mut self) -> Option<&str> {
        while !self.rest.is_empty() {
            let (line, rest) = self.rest.split_once('\n').unwrap_or((self.rest, ""));
            self.rest = rest;
            let line = line.trim();
            if !line.is_empty() && !line.starts_with('#') {
                return Some(line);
            }
        }
        None
    }
}

/// Parses `key = value`, trimming both sides. `None` if there is no `=`.
#[must_use]
pub fn parse_entry(line: &str) -> Option<Entry> {
    let (key, value) = line.split_once('=')?;
    Some(Entry {
        key: key.trim(),
        value: value.trim(),
    })
}

/// The longer of two strings; `a` if they are the same length.
#[must_use]
pub fn longer(a: &str, b: &str) -> &str {
    if b.len() > a.len() { b } else { a }
}

/// A config file's text.
pub struct Config {
    text: String,
}

impl Config {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }

    /// Every entry, in order. Lines without `=` are skipped.
    pub fn entries(&self) -> impl Iterator<Item = Entry> {
        Lines::new(&self.text).filter_map(parse_entry)
    }

    /// The value of the last entry with this key.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries()
            .filter(|e| e.key == key)
            .last()
            .map(|e| e.value)
    }

    /// The value for `key`, or `default` if there is none.
    #[must_use]
    pub fn get_or(&self, key: &str, default: &str) -> &str {
        self.get(key).unwrap_or(default)
    }
}
