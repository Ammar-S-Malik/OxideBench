use std::fmt;

use crate::value::Value;

/// A parsed JSON Pointer: a list of reference tokens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pointer {
    tokens: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PointerError {
    /// Not empty and not starting with `/`, or a bad `~` escape.
    Syntax,
    /// Nothing at this pointer.
    NotFound,
    /// An array index that isn't a plain non-negative integer.
    BadIndex(String),
}

impl Pointer {
    /// Parses `""` (the whole document) or `/a/b/0`. `~1` decodes to `/`
    /// and `~0` to `~`.
    ///
    /// # Errors
    /// `Syntax` for anything else.
    pub fn parse(text: &str) -> Result<Self, PointerError> {
        if text.is_empty() {
            return Ok(Self { tokens: Vec::new() });
        }
        let rest = text.strip_prefix('/').ok_or(PointerError::Syntax)?;
        let tokens = rest
            .split('/')
            .map(|raw| {
                let bad = raw
                    .match_indices('~')
                    .any(|(i, _)| !matches!(raw.as_bytes().get(i + 1), Some(b'0' | b'1')));
                if bad {
                    Err(PointerError::Syntax)
                } else {
                    Ok(raw.replace("~1", "/").replace("~0", "~"))
                }
            })
            .collect::<Result<_, _>>()?;
        Ok(Self { tokens })
    }

    #[must_use]
    pub fn tokens(&self) -> &[String] {
        &self.tokens
    }

    /// The pointer to the parent and the last token, or `None` for the root.
    #[must_use]
    pub fn split_last(&self) -> Option<(Pointer, &str)> {
        let (last, init) = self.tokens.split_last()?;
        Some((
            Pointer {
                tokens: init.to_vec(),
            },
            last,
        ))
    }

    /// Whether `self` is `other` or inside it.
    #[must_use]
    pub fn starts_with(&self, other: &Pointer) -> bool {
        self.tokens.starts_with(&other.tokens)
    }

    /// # Errors
    /// `NotFound` or `BadIndex`.
    pub fn get<'v>(&self, mut v: &'v Value) -> Result<&'v Value, PointerError> {
        for t in &self.tokens {
            v = match v {
                Value::Object(_) => v.field(t).ok_or(PointerError::NotFound)?,
                Value::Array(items) => items.get(index(t)?).ok_or(PointerError::NotFound)?,
                _ => return Err(PointerError::NotFound),
            };
        }
        Ok(v)
    }

    /// # Errors
    /// `NotFound` or `BadIndex`.
    pub fn get_mut<'v>(&self, mut v: &'v mut Value) -> Result<&'v mut Value, PointerError> {
        for t in &self.tokens {
            v = match v {
                Value::Object(_) => v.field_mut(t).ok_or(PointerError::NotFound)?,
                Value::Array(items) => items.get_mut(index(t)?).ok_or(PointerError::NotFound)?,
                _ => return Err(PointerError::NotFound),
            };
        }
        Ok(v)
    }
}

/// An array index token: `0`, or digits with no leading zero.
pub(crate) fn index(token: &str) -> Result<usize, PointerError> {
    let plain = !token.is_empty()
        && token.bytes().all(|b| b.is_ascii_digit())
        && (token == "0" || !token.starts_with('0'));
    if !plain {
        return Err(PointerError::BadIndex(token.to_string()));
    }
    token
        .parse()
        .map_err(|_| PointerError::BadIndex(token.to_string()))
}

impl fmt::Display for Pointer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for t in &self.tokens {
            write!(f, "/{}", t.replace('~', "~0").replace('/', "~1"))?;
        }
        Ok(())
    }
}
