use crate::field::{FieldError, Spec, parse_field};
use crate::time::{DateTime, weekday};

const MINUTE: Spec = Spec {
    min: 0,
    max: 59,
    names: &[],
    alias: None,
};
const HOUR: Spec = Spec {
    min: 0,
    max: 23,
    names: &[],
    alias: None,
};
const DAY: Spec = Spec {
    min: 1,
    max: 31,
    names: &[],
    alias: None,
};
const MONTH: Spec = Spec {
    min: 1,
    max: 12,
    names: &[
        "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
    ],
    alias: None,
};
const WEEKDAY: Spec = Spec {
    min: 0,
    max: 6,
    names: &["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"],
    alias: Some((7, 0)),
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// The schedule didn't have exactly five fields.
    FieldCount(usize),
    /// A field didn't parse; `field` is `minute`, `hour`, `day`, `month`
    /// or `weekday`.
    Field {
        field: &'static str,
        error: FieldError,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schedule {
    minutes: u64,
    hours: u64,
    days: u64,
    months: u64,
    weekdays: u64,
    /// Whether the day-of-month field was `*` (or started with `*`).
    any_day: bool,
    /// Whether the day-of-week field was `*` (or started with `*`).
    any_weekday: bool,
}

impl Schedule {
    /// Parses `minute hour day month weekday`, or one of `@yearly`,
    /// `@monthly`, `@weekly`, `@daily`, `@hourly`.
    ///
    /// # Errors
    /// See [`ParseError`].
    pub fn parse(text: &str) -> Result<Self, ParseError> {
        let text = match text.trim() {
            "@yearly" | "@annually" => "0 0 1 1 *",
            "@monthly" => "0 0 1 * *",
            "@weekly" => "0 0 * * 0",
            "@daily" | "@midnight" => "0 0 * * *",
            "@hourly" => "0 * * * *",
            other => other,
        };
        let fields: Vec<&str> = text.split_whitespace().collect();
        let [m, h, d, mo, w] = fields[..] else {
            return Err(ParseError::FieldCount(fields.len()));
        };
        let field = |name: &'static str, spec: &Spec, t: &str| {
            parse_field(spec, t).map_err(|error| ParseError::Field { field: name, error })
        };
        Ok(Self {
            minutes: field("minute", &MINUTE, m)?,
            hours: field("hour", &HOUR, h)?,
            days: field("day", &DAY, d)?,
            months: field("month", &MONTH, mo)?,
            weekdays: field("weekday", &WEEKDAY, w)?,
            any_day: d.starts_with('*'),
            any_weekday: w.starts_with('*'),
        })
    }

    fn day_matches(&self, t: DateTime) -> bool {
        let by_day = self.days & (1 << t.day) != 0;
        let by_weekday = self.weekdays & (1 << weekday(t.year, t.month, t.day)) != 0;
        // Classic cron: if both fields are restricted, either may match.
        if self.any_day || self.any_weekday {
            by_day && by_weekday
        } else {
            by_day || by_weekday
        }
    }

    /// Whether the schedule fires at `t`.
    #[must_use]
    pub fn matches(&self, t: DateTime) -> bool {
        self.months & (1 << t.month) != 0
            && self.day_matches(t)
            && self.hours & (1 << t.hour) != 0
            && self.minutes & (1 << t.minute) != 0
    }

    /// The first time strictly after `t` when the schedule fires, or `None`
    /// if it never fires within the following 5 years.
    #[must_use]
    pub fn next_after(&self, t: DateTime) -> Option<DateTime> {
        let mut c = t.plus_minute();
        while c.year <= t.year + 5 {
            if self.months & (1 << c.month) == 0 {
                c = c.next_month();
            } else if !self.day_matches(c) {
                c = c.next_day();
            } else if self.hours & (1 << c.hour) == 0 {
                c = c.next_hour();
            } else if self.minutes & (1 << c.minute) == 0 {
                c = c.plus_minute();
            } else {
                return Some(c);
            }
        }
        None
    }

    /// The next `n` firing times after `t`.
    #[must_use]
    pub fn upcoming(&self, t: DateTime, n: usize) -> Vec<DateTime> {
        let mut out = Vec::with_capacity(n);
        let mut cur = t;
        while out.len() < n {
            let Some(next) = self.next_after(cur) else {
                break;
            };
            out.push(next);
            cur = next;
        }
        out
    }
}
