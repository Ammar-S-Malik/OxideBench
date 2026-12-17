//! Summary statistics for one column of CSV text.

pub mod parse;
pub mod stats;

use std::fmt;

pub use parse::{UnterminatedQuote, split_line};
pub use stats::{Stats, summarize};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CsvError {
    NoHeader,
    UnknownColumn(String),
    UnterminatedQuote { line: usize },
    BadNumber { line: usize, value: String },
}

impl fmt::Display for CsvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoHeader => f.write_str("no header line"),
            Self::UnknownColumn(c) => write!(f, "no column named {c:?}"),
            Self::UnterminatedQuote { line } => write!(f, "line {line}: unterminated quote"),
            Self::BadNumber { line, value } => write!(f, "line {line}: not a number: {value:?}"),
        }
    }
}

impl std::error::Error for CsvError {}

/// Statistics of the numbers in column `column`.
///
/// The first line is the header; header names are compared after trimming
/// spaces. Every later line is a row, except blank lines, which are skipped.
/// A cell that is empty after trimming, or missing because the row is short,
/// is skipped. Other cells are trimmed and parsed as `f64`. Line numbers in
/// errors count every line of `text`, starting at 1. Returns `Ok(None)` when
/// the column has no numbers.
pub fn column_stats(text: &str, column: &str) -> Result<Option<Stats>, CsvError> {
    let mut lines = text.lines().enumerate().map(|(i, l)| (i + 1, l));
    let (header_line, header) = lines.next().ok_or(CsvError::NoHeader)?;
    let names =
        split_line(header).map_err(|_| CsvError::UnterminatedQuote { line: header_line })?;
    let index = names
        .iter()
        .position(|n| n.trim() == column)
        .ok_or_else(|| CsvError::UnknownColumn(column.to_owned()))?;
    let mut values = Vec::new();
    for (line, text) in lines {
        if text.trim().is_empty() {
            continue;
        }
        let cells = split_line(text).map_err(|_| CsvError::UnterminatedQuote { line })?;
        let cell = cells.get(index).map_or("", |c| c.trim());
        if cell.is_empty() {
            continue;
        }
        let v: f64 = cell.parse().map_err(|_| CsvError::BadNumber {
            line,
            value: cell.to_owned(),
        })?;
        values.push(v);
    }
    Ok(summarize(&values))
}
