use std::fmt;

use crate::{Params, Pattern, PatternError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouteError {
    BadPattern(PatternError),
    /// The same method and pattern were added twice.
    Duplicate {
        method: String,
        pattern: String,
    },
}

impl fmt::Display for RouteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

/// The result of [`Router::lookup`].
#[derive(Debug, PartialEq, Eq)]
pub enum Lookup<'a, T> {
    Found {
        value: &'a T,
        params: Params,
    },
    /// The path matches a route, but not for this method. Lists the methods
    /// that would match, sorted and without repeats.
    MethodNotAllowed(Vec<String>),
    NotFound,
}

type Captures = Vec<(String, String)>;

struct Route<T> {
    method: String,
    text: String,
    pattern: Pattern,
    value: T,
}

pub struct Router<T> {
    routes: Vec<Route<T>>,
}

impl<T> Default for Router<T> {
    fn default() -> Self {
        Self { routes: Vec::new() }
    }
}

impl<T> Router<T> {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a route. Methods are compared without regard to case.
    ///
    /// # Errors
    /// A bad pattern, or the same method and pattern added before.
    pub fn add(&mut self, method: &str, pattern: &str, value: T) -> Result<(), RouteError> {
        let parsed = Pattern::parse(pattern).map_err(RouteError::BadPattern)?;
        let method = method.to_ascii_uppercase();
        if self
            .routes
            .iter()
            .any(|r| r.method == method && r.pattern == parsed)
        {
            return Err(RouteError::Duplicate {
                method,
                pattern: pattern.to_string(),
            });
        }
        self.routes.push(Route {
            method,
            text: pattern.to_string(),
            pattern: parsed,
            value,
        });
        Ok(())
    }

    /// Finds the most specific route matching `path`. Paths are compared
    /// segment by segment before decoding, so an encoded `/` (`%2F`) stays
    /// inside one segment.
    #[must_use]
    pub fn lookup(&self, method: &str, path: &str) -> Lookup<'_, T> {
        let decoded = crate::percent_decode(path);
        let segments = crate::split_path(&decoded);
        let mut matching: Vec<(&Route<T>, Captures)> = self
            .routes
            .iter()
            .filter_map(|r| r.pattern.matches(&segments).map(|c| (r, c)))
            .collect();
        if matching.is_empty() {
            return Lookup::NotFound;
        }
        matching.sort_by_key(|(r, _)| std::cmp::Reverse(r.pattern.specificity()));
        if let Some((route, captures)) = matching
            .iter()
            .find(|(r, _)| r.method.eq_ignore_ascii_case(method))
        {
            return Lookup::Found {
                value: &route.value,
                params: Params::new(captures.clone()),
            };
        }
        let allowed: Vec<String> = matching
            .into_iter()
            .map(|(r, _)| r.method.clone())
            .collect();
        Lookup::MethodNotAllowed(allowed)
    }

    /// The patterns added so far, in the order they were added.
    #[must_use]
    pub fn patterns(&self) -> Vec<&str> {
        self.routes.iter().map(|r| r.text.as_str()).collect()
    }
}
