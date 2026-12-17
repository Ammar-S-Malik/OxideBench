//! A zero-copy INI parser: everything it returns borrows from the input.

/// Lines of a text with their 1-based numbers.
pub struct Lines<'a> {
    rest: Option<&'a str>,
    number: usize,
}

impl<'a> Lines<'a> {
    #[must_use]
    pub fn new(text: &'a str) -> Self {
        Self {
            rest: Some(text),
            number: 0,
        }
    }
}

impl<'a> Iterator for Lines<'a> {
    type Item = (usize, &'a str);

    fn next(&mut self) -> Option<Self::Item> {
        let rest = self.rest?;
        self.number += 1;
        let Some((line, tail)) = rest.split_once('\n') else {
            self.rest = None;
            return Some((self.number, rest));
        };
        self.rest = Some(tail);
        Some((self.number, line.strip_suffix('\r').unwrap_or(line)))
    }
}

/// The line without a `;` or `#` comment, trimmed.
#[must_use]
pub fn strip_comment(line: &str) -> &str {
    let end = line.find([';', '#']).unwrap_or(line.len());
    line[..end].trim()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section<'a> {
    pub name: &'a str,
    pub entries: Vec<(&'a str, &'a str)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ini<'a> {
    pub sections: Vec<Section<'a>>,
}

/// Parses `[section]` headers and `key = value` lines. Entries before the
/// first header go in a section named `""`. Blank and comment lines are
/// ignored.
///
/// # Errors
/// A line that is none of those, or a header with an empty name.
pub fn parse(text: &str) -> Result<Ini<'_>, ParseError> {
    let mut sections = vec![Section {
        name: "",
        entries: Vec::new(),
    }];
    for (n, raw) in Lines::new(text) {
        let line = strip_comment(raw);
        if line.is_empty() {
            continue;
        }
        if let Some(inner) = line.strip_prefix('[') {
            let name = inner
                .strip_suffix(']')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| ParseError {
                    line: n,
                    message: format!("bad section header {line:?}"),
                })?;
            sections.push(Section {
                name,
                entries: Vec::new(),
            });
        } else if let Some((k, v)) = line.split_once('=') {
            let section = sections.last_mut().expect("never empty");
            section.entries.push((k.trim(), v.trim()));
        } else {
            return Err(ParseError {
                line: n,
                message: format!("expected key = value, got {line:?}"),
            });
        }
    }
    if sections[0].entries.is_empty() {
        sections.remove(0);
    }
    Ok(Ini { sections })
}

impl<'a> Ini<'a> {
    /// The first section with this name.
    #[must_use]
    pub fn section(&self, name: &str) -> Option<&Section<'a>> {
        self.sections.iter().find(|s| s.name == name)
    }

    /// The last value for `key` in the first section named `section`.
    #[must_use]
    pub fn get(&self, section: &str, key: &str) -> Option<&'a str> {
        self.section(section)?
            .entries
            .iter()
            .rev()
            .find(|(k, _)| *k == key)
            .map(|&(_, v)| v)
    }

    /// Like `get`, falling back to `default`.
    #[must_use]
    pub fn get_or<'b>(&self, section: &str, key: &str, default: &'b str) -> &'b str
    where
        'a: 'b,
    {
        self.get(section, key).unwrap_or(default)
    }

    /// Keys of a section, in order (repeats included).
    pub fn keys(&self, section: &str) -> impl Iterator<Item = &'a str> + '_ {
        self.section(section)
            .into_iter()
            .flat_map(|s| s.entries.iter().map(|&(k, _)| k))
    }

    /// The longest value anywhere; the first one on ties.
    #[must_use]
    pub fn longest_value(&self) -> Option<&'a str> {
        self.sections
            .iter()
            .flat_map(|s| s.entries.iter().map(|&(_, v)| v))
            .reduce(|best, v| if v.len() > best.len() { v } else { best })
    }
}

/// Every `(section, key, value)` of `over` whose value differs from (or is
/// missing in) `base`.
#[must_use]
pub fn changes<'a>(base: &Ini<'_>, over: &Ini<'a>) -> Vec<(&'a str, &'a str, &'a str)> {
    let mut out = Vec::new();
    for s in &over.sections {
        for &(k, v) in &s.entries {
            if base.get(s.name, k) != Some(v) {
                out.push((s.name, k, v));
            }
        }
    }
    out
}
