//! Imports bank statement lines and summarises them by month.

mod categorize;
mod dates;
mod money;
mod report;

pub use categorize::{Rule, categorize};
pub use dates::{Date, parse_date};
pub use money::{format_cents, parse_amount};
pub use report::{MonthSummary, monthly_report};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Txn {
    pub date: Date,
    pub amount_cents: i64,
    pub description: String,
    pub category: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportError {
    WrongFieldCount { line: usize, found: usize },
    BadDate { line: usize, text: String },
    BadAmount { line: usize, text: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Import {
    pub txns: Vec<Txn>,
    /// Line numbers of lines that repeat an earlier transaction exactly
    /// (same date, amount and description). They are not in `txns`.
    pub duplicates: Vec<usize>,
}

/// Parses `date;amount;description` lines. Blank lines and lines starting
/// with `#` are skipped. Line numbers start at 1.
///
/// # Errors
/// The first line that can't be parsed.
pub fn import(text: &str, rules: &[Rule]) -> Result<Import, ImportError> {
    let mut out = Import::default();
    for (i, raw) in text.lines().enumerate() {
        let line = i + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = trimmed.split(';').map(str::trim).collect();
        let [date, amount, description] = fields[..] else {
            return Err(ImportError::WrongFieldCount {
                line,
                found: fields.len(),
            });
        };
        let date = parse_date(date).ok_or_else(|| ImportError::BadDate {
            line,
            text: date.to_string(),
        })?;
        let amount_cents = parse_amount(amount).ok_or_else(|| ImportError::BadAmount {
            line,
            text: amount.to_string(),
        })?;
        let txn = Txn {
            date,
            amount_cents,
            description: description.to_string(),
            category: categorize(description, rules),
        };
        if out.txns.iter().any(|t| {
            t.date == txn.date
                && t.amount_cents == txn.amount_cents
                && t.description == txn.description
        }) {
            out.duplicates.push(line);
        } else {
            out.txns.push(txn);
        }
    }
    Ok(out)
}
