//! Amounts of money in whole cents.

use std::fmt;
use std::str::FromStr;

/// An amount in whole cents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Money(pub i64);

/// Text that isn't a valid amount.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BadAmount(pub String);

impl FromStr for Money {
    type Err = BadAmount;

    /// Parses `12`, `12.5`, `12.05` or `-3.10`: an optional minus sign,
    /// digits, and optionally a dot followed by one or two digits.
    fn from_str(s: &str) -> Result<Self, BadAmount> {
        let bad = || BadAmount(s.to_owned());
        let (negative, digits) = match s.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, s),
        };
        let (whole, frac) = match digits.split_once('.') {
            Some((w, f)) if !f.is_empty() && f.len() <= 2 => (w, f),
            Some(_) => return Err(bad()),
            None => (digits, ""),
        };
        let all_digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
        if !all_digits(whole) || !(frac.is_empty() || all_digits(frac)) {
            return Err(bad());
        }
        let whole: i64 = whole.parse().map_err(|_| bad())?;
        let frac_cents: i64 = match frac.len() {
            0 => 0,
            1 => frac.parse::<i64>().map_err(|_| bad())? * 10,
            _ => frac.parse().map_err(|_| bad())?,
        };
        let cents = whole
            .checked_mul(100)
            .and_then(|w| w.checked_add(frac_cents))
            .ok_or_else(bad)?;
        Ok(Self(if negative { -cents } else { cents }))
    }
}

impl fmt::Display for Money {
    /// Two decimals, with a leading minus sign for negative amounts.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.0 < 0 { "-" } else { "" };
        let abs = self.0.unsigned_abs();
        write!(f, "{sign}{}.{:02}", abs / 100, abs % 100)
    }
}
