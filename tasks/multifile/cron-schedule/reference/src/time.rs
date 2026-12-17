/// A calendar date and time to the minute (no time zone).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DateTime {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
}

impl DateTime {
    /// # Panics
    /// If the date or time doesn't exist.
    #[must_use]
    pub fn new(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> Self {
        assert!(
            (1..=12).contains(&month)
                && (1..=days_in_month(year, month)).contains(&day)
                && hour < 24
                && minute < 60,
            "no such time: {year}-{month}-{day} {hour}:{minute}"
        );
        Self {
            year,
            month,
            day,
            hour,
            minute,
        }
    }

    /// The next minute.
    #[must_use]
    pub fn plus_minute(self) -> Self {
        if self.minute < 59 {
            return Self {
                minute: self.minute + 1,
                ..self
            };
        }
        self.next_hour()
    }

    /// The start of the next hour.
    #[must_use]
    pub fn next_hour(self) -> Self {
        if self.hour < 23 {
            return Self {
                hour: self.hour + 1,
                minute: 0,
                ..self
            };
        }
        self.next_day()
    }

    /// Midnight at the start of the next day.
    #[must_use]
    pub fn next_day(self) -> Self {
        if self.day < days_in_month(self.year, self.month) {
            return Self {
                day: self.day + 1,
                hour: 0,
                minute: 0,
                ..self
            };
        }
        self.next_month()
    }

    /// Midnight on the first day of the next month.
    #[must_use]
    pub fn next_month(self) -> Self {
        let (year, month) = if self.month == 12 {
            (self.year + 1, 1)
        } else {
            (self.year, self.month + 1)
        };
        Self {
            year,
            month,
            day: 1,
            hour: 0,
            minute: 0,
        }
    }
}

impl std::fmt::Display for DateTime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:04}-{:02}-{:02} {:02}:{:02}",
            self.year, self.month, self.day, self.hour, self.minute
        )
    }
}

fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// # Panics
/// If `month` is not 1 to 12.
#[must_use]
pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(year) => 29,
        2 => 28,
        _ => panic!("no month {month}"),
    }
}

/// Day of the week, 0 = Sunday through 6 = Saturday.
#[must_use]
pub fn weekday(year: i32, month: u32, day: u32) -> u32 {
    const OFFSETS: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if month < 3 { year - 1 } else { year };
    let m = usize::try_from(month - 1).expect("month fits");
    let d = i32::try_from(day).expect("day fits");
    let w = (y + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + OFFSETS[m] + d)
        .rem_euclid(7);
    u32::try_from(w).expect("0..7")
}
