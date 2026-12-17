use crate::Error;

/// A piece of template source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Piece {
    Text(String),
    /// The inside of `{{ ... }}`, trimmed.
    Expr(String),
    /// The inside of `{% ... %}`, trimmed.
    Tag(String),
}

/// Splits a template into text, expressions and tags. Comments are dropped.
/// Empty text pieces are never produced.
///
/// # Errors
/// `Unclosed` for an opening without its closing pair.
pub fn lex(src: &str) -> Result<Vec<Piece>, Error> {
    let mut out = Vec::new();
    let mut pos = 0;
    while let Some(rel) = src[pos..].find('{') {
        let start = pos + rel;
        let close = match src[start + 1..].chars().next() {
            Some('{') => "}}",
            Some('%') => "%}",
            Some('#') => "#}",
            _ => {
                push_text(&mut out, &src[pos..=start]);
                pos = start + 1;
                continue;
            }
        };
        push_text(&mut out, &src[pos..start]);
        let inner_start = start + 2;
        let end = src[inner_start..]
            .find(close)
            .ok_or(Error::Unclosed(start))?
            + inner_start;
        let inner = src[inner_start..end].trim().to_string();
        match close {
            "}}" => out.push(Piece::Expr(inner)),
            "%}" => out.push(Piece::Tag(inner)),
            _ => {}
        }
        pos = end + 2;
    }
    if out.is_empty() {
        push_text(&mut out, &src[pos..]);
    }
    Ok(out)
}

fn push_text(out: &mut Vec<Piece>, text: &str) {
    if text.is_empty() {
        return;
    }
    if let Some(Piece::Text(prev)) = out.last_mut() {
        prev.push_str(text);
    } else {
        out.push(Piece::Text(text.to_string()));
    }
}
