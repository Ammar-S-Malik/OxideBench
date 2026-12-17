/// One token of a source line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    /// `name:` at the start of a line.
    Label(String),
    /// An instruction name, lower-cased.
    Op(String),
    Number(i64),
    /// Any other word (a label or variable name operand).
    Name(String),
}

/// Splits one line into tokens. Everything from `;` on is a comment.
/// Numbers are decimal with an optional sign, or `0x` hex.
///
/// # Errors
/// A malformed number, as its text.
pub fn tokenize_line(line: &str) -> Result<Vec<Token>, String> {
    let code = line.split_once(';').map_or(line, |(code, _)| code);
    let mut out = Vec::new();
    for (i, word) in code.split_whitespace().enumerate() {
        if i == 0 {
            if let Some(label) = word.strip_suffix(':') {
                out.push(Token::Label(label.to_string()));
            } else {
                out.push(Token::Op(word.to_ascii_lowercase()));
            }
            continue;
        }
        if out.len() == 1 && matches!(out[0], Token::Label(_)) {
            out.push(Token::Op(word.to_ascii_lowercase()));
            continue;
        }
        let starts_numeric = word
            .trim_start_matches(['-', '+'])
            .starts_with(|c: char| c.is_ascii_digit());
        if starts_numeric {
            out.push(Token::Number(
                parse_number(word).ok_or_else(|| word.to_string())?,
            ));
        } else {
            out.push(Token::Name(word.to_string()));
        }
    }
    Ok(out)
}

fn parse_number(word: &str) -> Option<i64> {
    let (neg, digits) = match word.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, word.strip_prefix('+').unwrap_or(word)),
    };
    let value = match digits.strip_prefix("0x") {
        Some(hex) => i64::from_str_radix(hex, 16).ok()?,
        None => digits.parse::<i64>().ok()?,
    };
    Some(if neg { -value } else { value })
}
