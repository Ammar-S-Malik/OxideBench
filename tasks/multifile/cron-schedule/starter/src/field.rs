/// Why one field of a schedule didn't parse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldError {
    /// Not a number or a known name.
    NotANumber(String),
    /// A value outside the field's range.
    OutOfRange(u32),
    /// A range whose start is after its end, or a step of 0.
    BadRange(String),
}

/// One field's allowed values and names.
pub struct Spec {
    pub min: u32,
    pub max: u32,
    /// Names for `min`, `min + 1`, ... (compared ignoring case).
    pub names: &'static [&'static str],
    /// Extra value accepted and mapped to another (day of week 7 -> 0).
    pub alias: Option<(u32, u32)>,
}

fn value(spec: &Spec, text: &str) -> Result<u32, FieldError> {
    if let Some(i) = spec.names.iter().position(|n| *n == text) {
        return Ok(spec.min + u32::try_from(i).expect("few names"));
    }
    let n: u32 = text
        .parse()
        .map_err(|_| FieldError::NotANumber(text.to_string()))?;
    if n < spec.min || n > spec.max {
        return Err(FieldError::OutOfRange(n));
    }
    if let Some((from, to)) = spec.alias
        && n == from
    {
        return Ok(to);
    }
    Ok(n)
}

/// Parses a field like `*`, `5`, `1-5`, `*/15`, `10-40/10` or `MON,WED-FRI`
/// into a bit set (bit `n` set means value `n` is allowed).
///
/// # Errors
/// See [`FieldError`].
pub fn parse_field(spec: &Spec, text: &str) -> Result<u64, FieldError> {
    let mut bits = 0u64;
    for part in text.split(',') {
        let (range, step) = match part.split_once('/') {
            Some((r, s)) => {
                let step: u32 = s
                    .parse()
                    .map_err(|_| FieldError::NotANumber(s.to_string()))?;
                if step == 0 {
                    return Err(FieldError::BadRange(part.to_string()));
                }
                (r, step)
            }
            None => (part, 1),
        };
        let (lo, hi) = if range == "*" {
            (spec.min, spec.max)
        } else if let Some((a, b)) = range.split_once('-') {
            (value(spec, a)?, value(spec, b)?)
        } else {
            let v = value(spec, range)?;
            // `5/10` means from 5 to the end in steps of 10.
            (v, if step > 1 { spec.max } else { v })
        };
        if lo > hi {
            return Err(FieldError::BadRange(part.to_string()));
        }
        let mut v = if step > 1 { spec.min } else { lo };
        while v <= hi {
            bits |= 1 << v;
            v += step;
        }
    }
    Ok(bits)
}
