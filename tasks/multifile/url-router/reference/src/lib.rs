//! A small HTTP path router.

mod params;
mod pattern;
mod router;

pub use params::{Params, percent_decode};
pub use pattern::{Pattern, PatternError, Segment};
pub use router::{Lookup, RouteError, Router};

/// Splits a request path into its raw segments. A trailing slash is ignored,
/// so `/a/b/` and `/a/b` give the same segments; `/` gives none.
#[must_use]
pub fn split_path(path: &str) -> Vec<&str> {
    let trimmed = path.strip_prefix('/').unwrap_or(path);
    let trimmed = trimmed.strip_suffix('/').unwrap_or(trimmed);
    if trimmed.is_empty() {
        Vec::new()
    } else {
        trimmed.split('/').collect()
    }
}
