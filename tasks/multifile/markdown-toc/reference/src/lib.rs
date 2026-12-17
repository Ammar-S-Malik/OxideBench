//! Builds a table of contents for a Markdown document.

pub mod heading;
pub mod slug;
pub mod toc;

pub use heading::{Heading, parse_headings};
pub use slug::{Slugger, slugify};
pub use toc::render_toc;
