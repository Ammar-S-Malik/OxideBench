//! Finding headings.

/// An ATX heading such as `## Install`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heading {
    pub level: u8,
    pub text: String,
}

/// Parses one line as a heading.
fn parse_line(line: &str) -> Option<Heading> {
    let hashes = line.bytes().take_while(|&b| b == b'#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let rest = &line[hashes..];
    if !(rest.is_empty() || rest.starts_with(' ')) {
        return None;
    }
    let mut text = rest.trim();
    let without_closing = text.trim_end_matches('#');
    if without_closing.is_empty() {
        text = "";
    } else if without_closing.ends_with(' ') {
        text = without_closing.trim_end();
    }
    Some(Heading {
        level: u8::try_from(hashes).expect("at most 6"),
        text: text.to_owned(),
    })
}

/// Every heading in `markdown`, in order.
///
/// A heading line starts with 1 to 6 `#` followed by a space or the end of
/// the line. Its text is trimmed, and a closing run of `#` is dropped when a
/// space comes before it. Lines inside fenced code blocks, which start and
/// end with lines beginning with three backticks, are not headings.
#[must_use]
pub fn parse_headings(markdown: &str) -> Vec<Heading> {
    let mut in_fence = false;
    let mut out = Vec::new();
    for line in markdown.lines() {
        if line.starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        out.extend(parse_line(line));
    }
    out
}
