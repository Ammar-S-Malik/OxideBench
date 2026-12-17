use std::fmt;

/// One segment of a route pattern.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Segment {
    /// Must equal this text.
    Static(String),
    /// `:name`: matches any one segment.
    Param(String),
    /// `*name`: matches the rest of the path, possibly nothing.
    Wildcard(String),
}

impl Segment {
    /// Lower is more specific.
    pub(crate) fn rank(&self) -> u8 {
        match self {
            Self::Static(_) => 0,
            Self::Param(_) => 1,
            Self::Wildcard(_) => 2,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatternError {
    /// The pattern does not start with `/`.
    MissingSlash,
    /// `:` or `*` with no name after it.
    EmptyName,
    /// A wildcard that is not the last segment.
    WildcardNotLast,
    /// Two captures with the same name.
    DuplicateName(String),
}

impl fmt::Display for PatternError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

/// A parsed route pattern such as `/users/:id/files/*path`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern {
    pub segments: Vec<Segment>,
}

impl Pattern {
    /// # Errors
    /// See [`PatternError`].
    pub fn parse(text: &str) -> Result<Self, PatternError> {
        if !text.starts_with('/') {
            return Err(PatternError::MissingSlash);
        }
        let raw = crate::split_path(text);
        let mut segments = Vec::with_capacity(raw.len());
        let mut names: Vec<&str> = Vec::new();
        for (i, part) in raw.iter().enumerate() {
            let seg = if let Some(name) = part.strip_prefix(':') {
                Segment::Param(name.to_string())
            } else if let Some(name) = part.strip_prefix('*') {
                if i + 1 != raw.len() {
                    return Err(PatternError::WildcardNotLast);
                }
                Segment::Wildcard(name.to_string())
            } else {
                Segment::Static((*part).to_string())
            };
            if let Segment::Param(name) | Segment::Wildcard(name) = &seg {
                if name.is_empty() {
                    return Err(PatternError::EmptyName);
                }
                if names.contains(&name.as_str()) {
                    return Err(PatternError::DuplicateName(name.clone()));
                }
                names.push(&part[1..]);
            }
            segments.push(seg);
        }
        Ok(Self { segments })
    }

    /// Matches raw (still percent-encoded) path segments, returning the
    /// captures as decoded `(name, value)` pairs.
    pub(crate) fn matches(&self, path: &[&str]) -> Option<Vec<(String, String)>> {
        let mut captures = Vec::new();
        for (i, seg) in self.segments.iter().enumerate() {
            match seg {
                Segment::Static(s) => {
                    if path.get(i) != Some(&s.as_str()) {
                        return None;
                    }
                }
                Segment::Param(name) => {
                    let value = path.get(i)?;
                    captures.push((name.clone(), crate::percent_decode(value)));
                }
                Segment::Wildcard(name) => {
                    let rest: Vec<String> = path
                        .get(i..)
                        .unwrap_or(&[])
                        .iter()
                        .map(|s| crate::percent_decode(s))
                        .collect();
                    captures.push((name.clone(), rest.join("/")));
                    return Some(captures);
                }
            }
        }
        (path.len() == self.segments.len()).then_some(captures)
    }

    /// Sort key: more specific patterns compare lower.
    pub(crate) fn specificity(&self) -> Vec<u8> {
        self.segments.iter().map(Segment::rank).collect()
    }
}
