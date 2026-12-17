//! A tiny `key = value` config format that borrows from its text.

/// One `key = value` line, borrowing from the config text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry<'a> {
    pub key: &'a str,
    pub value: &'a str,
}

/// The meaningful lines of a text: trimmed, skipping blank lines and lines
/// starting with `#`.
pub struct Lines<'a> {
    rest: &'a str,
}

impl<'a> Lines<'a> {
    #[must_use]
    pub fn new(text: &'a str) -> Lines<'a> {
        Lines { rest: text }
    }
}

impl<'a> Iterator for Lines<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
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
pub fn parse_entry(line: &str) -> Option<Entry<'_>> {
    let (key, value) = line.split_once('=')?;
    Some(Entry {
        key: key.trim(),
        value: value.trim(),
    })
}

/// The longer of two strings; `a` if they are the same length.
#[must_use]
pub fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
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
    pub fn entries(&self) -> impl Iterator<Item = Entry<'_>> {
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
    pub fn get_or<'a>(&'a self, key: &str, default: &'a str) -> &'a str {
        self.get(key).unwrap_or(default)
    }
}
