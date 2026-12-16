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
    let _ = input;
    todo!("split the input into tokens")
}
