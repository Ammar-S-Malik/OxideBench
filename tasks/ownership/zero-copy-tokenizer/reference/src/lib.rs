/// A token that borrows from the tokenized input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token<'a> {
    Ident(&'a str),
    Number(&'a str),
    Str(&'a str),
    Punct(char),
}

/// Returned when a string literal has no closing quote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TokenizeError {
    /// Byte offset of the opening quote.
    pub offset: usize,
}

pub fn tokenize(input: &str) -> Result<Vec<Token<'_>>, TokenizeError> {
    let mut tokens = Vec::new();
    let mut chars = input.char_indices().peekable();
    while let Some(&(start, c)) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else if c.is_alphabetic() || c == '_' {
            let mut end = start;
            while let Some(&(i, ch)) = chars.peek() {
                if ch.is_alphanumeric() || ch == '_' {
                    end = i + ch.len_utf8();
                    chars.next();
                } else {
                    break;
                }
            }
            tokens.push(Token::Ident(&input[start..end]));
        } else if c.is_ascii_digit() {
            let end = number_end(input.as_bytes(), start);
            while chars.next_if(|&(i, _)| i < end).is_some() {}
            tokens.push(Token::Number(&input[start..end]));
        } else if c == '"' {
            chars.next();
            let mut escaped = false;
            let mut close = None;
            for (i, ch) in chars.by_ref() {
                if escaped {
                    escaped = false;
                } else if ch == '\\' {
                    escaped = true;
                } else if ch == '"' {
                    close = Some(i);
                    break;
                }
            }
            let Some(end) = close else {
                return Err(TokenizeError { offset: start });
            };
            tokens.push(Token::Str(&input[start + 1..end]));
        } else {
            chars.next();
            tokens.push(Token::Punct(c));
        }
    }
    Ok(tokens)
}

fn number_end(bytes: &[u8], start: usize) -> usize {
    let digits_from = |mut i: usize| {
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        i
    };
    let end = digits_from(start);
    if end + 1 < bytes.len() && bytes[end] == b'.' && bytes[end + 1].is_ascii_digit() {
        digits_from(end + 1)
    } else {
        end
    }
}
