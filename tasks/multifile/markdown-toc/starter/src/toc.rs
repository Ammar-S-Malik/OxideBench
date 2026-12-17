//! Rendering the table of contents.

use std::fmt::Write as _;

use crate::heading::parse_headings;
use crate::slug::Slugger;

/// One line per heading of level `max_level` or less:
/// `- [text](#slug)`, indented by two spaces for each level below the
/// shallowest included level. Slugs are given to every heading in the
/// document, included or not, so they match the document's anchors.
#[must_use]
pub fn render_toc(markdown: &str, max_level: u8) -> String {
    let mut slugger = Slugger::new();
    let entries: Vec<(u8, String, String)> = parse_headings(markdown)
        .into_iter()
        .filter(|h| h.level <= max_level)
        .map(|h| {
            let slug = slugger.slug(&h.text);
            (h.level, h.text, slug)
        })
        .collect();
    let mut out = String::new();
    for (level, text, slug) in entries {
        let indent = usize::from(level - 1) * 2;
        let _ = writeln!(out, "{:indent$}- [{text}](#{slug})", "");
    }
    out
}
