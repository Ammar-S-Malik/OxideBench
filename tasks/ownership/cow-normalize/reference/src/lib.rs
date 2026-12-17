//! Text normalisation that only allocates when something changes.

use std::borrow::Cow;

/// Whether `s` is already trimmed with single ASCII spaces between words.
fn is_collapsed(s: &str) -> bool {
    let mut prev_space = true;
    for c in s.chars() {
        if c.is_whitespace() {
            if c != ' ' || prev_space {
                return false;
            }
            prev_space = true;
        } else {
            prev_space = false;
        }
    }
    !prev_space || s.is_empty()
}

#[must_use]
pub fn collapse_spaces(s: &str) -> Cow<'_, str> {
    if is_collapsed(s) {
        return Cow::Borrowed(s);
    }
    Cow::Owned(s.split_whitespace().collect::<Vec<_>>().join(" "))
}

fn html_entity(c: char) -> Option<&'static str> {
    match c {
        '&' => Some("&amp;"),
        '<' => Some("&lt;"),
        '>' => Some("&gt;"),
        '"' => Some("&quot;"),
        '\'' => Some("&#39;"),
        _ => None,
    }
}

#[must_use]
pub fn escape_html(s: &str) -> Cow<'_, str> {
    let Some(first) = s.find(|c| html_entity(c).is_some()) else {
        return Cow::Borrowed(s);
    };
    let mut out = String::with_capacity(s.len() + 8);
    out.push_str(&s[..first]);
    for c in s[first..].chars() {
        match html_entity(c) {
            Some(e) => out.push_str(e),
            None => out.push(c),
        }
    }
    Cow::Owned(out)
}

#[must_use]
pub fn normalize_path(p: &str) -> Cow<'_, str> {
    let unchanged = !p.contains('\\') && !p.contains("//") && (p == "/" || !p.ends_with('/'));
    if unchanged {
        return Cow::Borrowed(p);
    }
    let mut out = String::with_capacity(p.len());
    for c in p.chars() {
        let c = if c == '\\' { '/' } else { c };
        if !(c == '/' && out.ends_with('/')) {
            out.push(c);
        }
    }
    if out.len() > 1 && out.ends_with('/') {
        out.pop();
    }
    Cow::Owned(out)
}

#[must_use]
pub fn clean(s: &str) -> Cow<'_, str> {
    match collapse_spaces(s) {
        Cow::Borrowed(b) => escape_html(b),
        Cow::Owned(o) => match escape_html(&o) {
            Cow::Borrowed(_) => Cow::Owned(o),
            Cow::Owned(escaped) => Cow::Owned(escaped),
        },
    }
}

#[must_use]
pub fn clean_all(lines: &[String]) -> Vec<Cow<'_, str>> {
    lines.iter().map(|l| clean(l)).collect()
}
