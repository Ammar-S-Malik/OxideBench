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
    pub fn then<F>(self, step: F) -> Self
    where
        F: for<'a> Fn(&'a str) -> Cow<'a, str> + Send + Sync + 'static,
    {
        let _ = step;
        todo!()
    }

    #[must_use]
    pub fn run<'a>(&self, input: &'a str) -> Cow<'a, str> {
        let _ = (&self.steps, input);
        todo!()
    }

    #[must_use]
    pub fn run_fields<'a>(&self, input: &'a str, sep: char) -> Vec<Cow<'a, str>> {
        let _ = (input, sep);
        todo!()
    }
}

pub fn trim() -> impl for<'a> Fn(&'a str) -> Cow<'a, str> + Send + Sync + 'static {
    |_s: &str| todo!()
}

pub fn strip_prefix(
    prefix: &str,
) -> impl for<'a> Fn(&'a str) -> Cow<'a, str> + Send + Sync + 'static {
    let _ = prefix;
    |_s: &str| todo!()
}

pub fn lowercase() -> impl for<'a> Fn(&'a str) -> Cow<'a, str> + Send + Sync + 'static {
    |_s: &str| todo!()
}

pub fn replace(
    from: &str,
    to: &str,
) -> impl for<'a> Fn(&'a str) -> Cow<'a, str> + Send + Sync + 'static {
    let _ = (from, to);
    |_s: &str| todo!()
}

pub fn truncate_chars(
    n: usize,
) -> impl for<'a> Fn(&'a str) -> Cow<'a, str> + Send + Sync + 'static {
    let _ = n;
    |_s: &str| todo!()
}
