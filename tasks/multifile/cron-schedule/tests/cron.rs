// OXIDEBENCH-CANARY-37e97d03a35c6901c1ea6cfae8fbbf32
use cron_schedule::{DateTime, FieldError, ParseError, Schedule, days_in_month, weekday};

fn dt(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> DateTime {
    DateTime::new(y, mo, d, h, mi)
}

fn next(s: &str, t: DateTime) -> Option<String> {
    Schedule::parse(s)
        .unwrap()
        .next_after(t)
        .map(|d| d.to_string())
}

#[test]
fn calendar_helpers() {
    assert_eq!(weekday(2024, 1, 1), 1, "Monday");
    assert_eq!(weekday(2000, 1, 1), 6, "Saturday");
    assert_eq!(weekday(2024, 2, 29), 4, "Thursday");
    assert_eq!(weekday(2026, 12, 25), 5, "Friday");
    assert_eq!(weekday(1900, 3, 1), 4, "Thursday");
    assert_eq!(days_in_month(2024, 2), 29);
    assert_eq!(days_in_month(2100, 2), 28);
    assert_eq!(days_in_month(2000, 2), 29);
    assert_eq!(dt(2026, 12, 31, 23, 59).plus_minute(), dt(2027, 1, 1, 0, 0));
}

#[test]
fn simple_schedules() {
    let t = dt(2026, 12, 17, 10, 30);
    assert_eq!(next("* * * * *", t).as_deref(), Some("2026-12-17 10:31"));
    assert_eq!(next("0 * * * *", t).as_deref(), Some("2026-12-17 11:00"));
    assert_eq!(
        next("30 10 * * *", t).as_deref(),
        Some("2026-12-18 10:30"),
        "strictly after"
    );
    assert_eq!(next("@daily", t).as_deref(), Some("2026-12-18 00:00"));
    assert_eq!(next("@yearly", t).as_deref(), Some("2027-01-01 00:00"));
    assert_eq!(next("@weekly", t).as_deref(), Some("2026-12-20 00:00"));
    assert_eq!(next("0 0 29 2 *", t).as_deref(), Some("2028-02-29 00:00"));
    assert_eq!(next("0 0 30 2 *", t), None);
}

#[test]
fn steps_ranges_and_lists() {
    let s = Schedule::parse("5-59/15 9-17 * * *").unwrap();
    let mins: Vec<u32> = s
        .upcoming(dt(2026, 12, 17, 8, 0), 5)
        .iter()
        .map(|d| d.minute)
        .collect();
    assert_eq!(mins, [5, 20, 35, 50, 5]);
    let t = dt(2026, 12, 17, 17, 50);
    assert_eq!(
        Schedule::parse("5-59/15 9-17 * * *")
            .unwrap()
            .next_after(t)
            .map(|d| d.to_string()),
        Some("2026-12-18 09:05".into())
    );
    let s = Schedule::parse("0 0,12 1,15 * *").unwrap();
    let got: Vec<String> = s
        .upcoming(dt(2026, 12, 14, 0, 0), 4)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        got,
        [
            "2026-12-15 00:00",
            "2026-12-15 12:00",
            "2027-01-01 00:00",
            "2027-01-01 12:00"
        ]
    );
    assert_eq!(
        next("10/20 * * * *", dt(2026, 1, 1, 0, 30)).as_deref(),
        Some("2026-01-01 00:50")
    );
}

#[test]
fn names_and_weekdays() {
    let fridays = Schedule::parse("0 9 * * MON-FRI").unwrap();
    assert!(fridays.matches(dt(2026, 12, 18, 9, 0)), "Friday");
    assert!(!fridays.matches(dt(2026, 12, 19, 9, 0)), "Saturday");
    assert_eq!(
        Schedule::parse("0 9 * * 7").unwrap(),
        Schedule::parse("0 9 * * sun").unwrap()
    );
    assert_eq!(
        Schedule::parse("0 0 1 jan,Jul *").unwrap(),
        Schedule::parse("0 0 1 1,7 *").unwrap()
    );
    assert_eq!(
        next("0 8 * * MON", dt(2027, 1, 20, 12, 0)).as_deref(),
        Some("2027-01-25 08:00"),
        "January dates need the right weekday"
    );
    assert_eq!(
        next("0 8 * feb TUE", dt(2027, 1, 1, 0, 0)).as_deref(),
        Some("2027-02-02 08:00")
    );
}

#[test]
fn day_of_month_or_day_of_week() {
    let s = Schedule::parse("0 0 1 * MON").unwrap();
    let got: Vec<String> = s
        .upcoming(dt(2026, 12, 25, 0, 0), 3)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        got,
        ["2026-12-28 00:00", "2027-01-01 00:00", "2027-01-04 00:00"]
    );
    let s = Schedule::parse("0 0 1-7 * */1").unwrap();
    assert!(
        s.matches(dt(2027, 1, 3, 0, 0)),
        "a starred weekday field means AND"
    );
    assert!(!s.matches(dt(2027, 1, 8, 0, 0)));
}

#[test]
fn parse_errors() {
    assert_eq!(Schedule::parse("* * *"), Err(ParseError::FieldCount(3)));
    assert_eq!(
        Schedule::parse("60 * * * *"),
        Err(ParseError::Field {
            field: "minute",
            error: FieldError::OutOfRange(60)
        })
    );
    assert_eq!(
        Schedule::parse("* * 0 * *"),
        Err(ParseError::Field {
            field: "day",
            error: FieldError::OutOfRange(0)
        })
    );
    assert_eq!(
        Schedule::parse("* * * FOO *"),
        Err(ParseError::Field {
            field: "month",
            error: FieldError::NotANumber("FOO".into())
        })
    );
    assert_eq!(
        Schedule::parse("* 5-1 * * *"),
        Err(ParseError::Field {
            field: "hour",
            error: FieldError::BadRange("5-1".into())
        })
    );
    assert_eq!(
        Schedule::parse("*/0 * * * *"),
        Err(ParseError::Field {
            field: "minute",
            error: FieldError::BadRange("*/0".into())
        })
    );
    assert_eq!(
        Schedule::parse("* * * * 8"),
        Err(ParseError::Field {
            field: "weekday",
            error: FieldError::OutOfRange(8)
        })
    );
}
