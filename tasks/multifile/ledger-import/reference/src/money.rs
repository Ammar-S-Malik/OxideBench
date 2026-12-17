/// Parses an amount into cents. Accepts an optional leading `-` or `+`,
/// accounting negatives in parentheses like `(12.00)`, `,` as a thousands
/// separator in the whole part, and up to two decimals (`12.5` is 1250).
#[must_use]
pub fn parse_amount(text: &str) -> Option<i64> {
    let text = text.trim();
    let (negative, body) =
        if let Some(inner) = text.strip_prefix('(').and_then(|t| t.strip_suffix(')')) {
            (true, inner)
        } else if let Some(rest) = text.strip_prefix('-') {
            (true, rest)
        } else {
            (false, text.strip_prefix('+').unwrap_or(text))
        };
    let (whole, frac) = body.split_once('.').unwrap_or((body, ""));
    let whole: String = whole.chars().filter(|&c| c != ',').collect();
    if whole.is_empty() || !whole.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if frac.len() > 2 || !frac.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mut cents: i64 = whole.parse::<i64>().ok()?.checked_mul(100)?;
    let frac_value: i64 = match frac.len() {
        0 => 0,
        1 => frac.parse::<i64>().ok()? * 10,
        _ => frac.parse().ok()?,
    };
    cents = cents.checked_add(frac_value)?;
    Some(if negative { -cents } else { cents })
}

/// Formats cents like `-1,234.50`.
#[must_use]
pub fn format_cents(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let abs = cents.unsigned_abs();
    let whole = (abs / 100).to_string();
    let mut grouped = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(c);
    }
    format!("{sign}{grouped}.{:02}", abs % 100)
}
