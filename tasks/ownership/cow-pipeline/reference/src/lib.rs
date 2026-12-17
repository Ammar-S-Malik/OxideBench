//! A text pipeline whose steps borrow whenever they can.

use std::borrow::Cow;

/// One step of a pipeline.
pub type Step = Box<dyn for<'a> Fn(&'a str) -> Cow<'a, str> + Send + Sync>;

/// Steps applied in order.
#[derive(Default)]
pub struct Pipeline {
    steps: Vec<Step>,
}

impl Pipeline {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn then<F>(mut self, step: F) -> Self
    where
        F: for<'a> Fn(&'a str) -> Cow<'a, str> + Send + Sync + 'static,
    {
        self.steps.push(Box::new(step));
        self
    }

    #[must_use]
    pub fn run<'a>(&self, input: &'a str) -> Cow<'a, str> {
        let mut current = Cow::Borrowed(input);
        for step in &self.steps {
            current = match current {
                Cow::Borrowed(s) => step(s),
                Cow::Owned(owned) => match step(&owned) {
                    // The step kept the whole owned string: reuse it.
                    Cow::Borrowed(b) if b.len() == owned.len() => Cow::Owned(owned),
                    Cow::Borrowed(b) => Cow::Owned(b.to_owned()),
                    Cow::Owned(new) => Cow::Owned(new),
                },
            };
        }
        current
    }

    #[must_use]
    pub fn run_fields<'a>(&self, input: &'a str, sep: char) -> Vec<Cow<'a, str>> {
        input.split(sep).map(|field| self.run(field)).collect()
    }
}

pub fn trim() -> impl for<'a> Fn(&'a str) -> Cow<'a, str> + Send + Sync + 'static {
    |s: &str| Cow::Borrowed(s.trim())
}

pub fn strip_prefix(
    prefix: &str,
) -> impl for<'a> Fn(&'a str) -> Cow<'a, str> + Send + Sync + 'static {
    let prefix = prefix.to_owned();
    move |s: &str| Cow::Borrowed(s.strip_prefix(prefix.as_str()).unwrap_or(s))
}

pub fn lowercase() -> impl for<'a> Fn(&'a str) -> Cow<'a, str> + Send + Sync + 'static {
    |s: &str| {
        if s.chars().any(char::is_uppercase) {
            Cow::Owned(s.to_lowercase())
        } else {
            Cow::Borrowed(s)
        }
    }
}

/// # Panics
///
/// Panics if `from` is empty.
pub fn replace(
    from: &str,
    to: &str,
) -> impl for<'a> Fn(&'a str) -> Cow<'a, str> + Send + Sync + 'static {
    assert!(!from.is_empty(), "replace: `from` must not be empty");
    let (from, to) = (from.to_owned(), to.to_owned());
    move |s: &str| {
        if s.contains(from.as_str()) {
            Cow::Owned(s.replace(from.as_str(), &to))
        } else {
            Cow::Borrowed(s)
        }
    }
}

pub fn truncate_chars(
    n: usize,
) -> impl for<'a> Fn(&'a str) -> Cow<'a, str> + Send + Sync + 'static {
    move |s: &str| {
        let end = s.char_indices().nth(n).map_or(s.len(), |(i, _)| i);
        Cow::Borrowed(&s[..end])
    }
}
