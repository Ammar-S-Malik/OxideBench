//! Splitting CSV lines into fields.

/// A quoted field with no closing quote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnterminatedQuote;

/// Splits one CSV line into fields.
///
/// Fields are separated by commas. A field starting with `"` is quoted: it
/// runs to the next `"` that isn't doubled, may contain commas, and `""`
/// inside it stands for one `"`. Anything after the closing quote, up to the
/// next comma, is kept as is. Unquoted fields are kept as they are, spaces
/// included. A line ending in a comma ends with an empty field, and an empty
/// line is a single empty field.
pub fn split_line(line: &str) -> Result<Vec<String>, UnterminatedQuote> {
    let mut fields = Vec::new();
    let mut chars = line.chars().peekable();
    loop {
        let mut field = String::new();
        if chars.peek() == Some(&'"') {
            chars.next();
            loop {
                match chars.next() {
                    None => return Err(UnterminatedQuote),
                    Some('"') => {
                        if chars.peek() == Some(&'"') {
                            chars.next();
                            field.push('"');
                        } else {
                            break;
                        }
                    }
                    Some(c) => field.push(c),
                }
            }
        }
        while let Some(c) = chars.next_if(|&c| c != ',') {
            field.push(c);
        }
        fields.push(field);
        if chars.next().is_none() {
            return Ok(fields);
        }
    }
}
