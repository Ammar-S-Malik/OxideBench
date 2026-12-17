// OXIDEBENCH-CANARY-b0a52f612e91bf74280c9def44a27982
use csv_stats::{CsvError, Stats, UnterminatedQuote, column_stats, split_line, summarize};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn splits_plain_and_quoted_fields() {
    assert_eq!(split_line("a, b ,c").unwrap(), ["a", " b ", "c"]);
    assert_eq!(split_line(r#""x,y",z"#).unwrap(), ["x,y", "z"]);
    assert_eq!(
        split_line(r#""say ""hi""",2"#).unwrap(),
        [r#"say "hi""#, "2"]
    );
    assert_eq!(split_line(r#""""""#).unwrap(), [r#"""#]);
    assert_eq!(split_line(r#""a"b,c"#).unwrap(), ["ab", "c"]);
    assert_eq!(split_line(r#""open,"#), Err(UnterminatedQuote));
}

#[test]
fn empty_fields() {
    assert_eq!(split_line("a,b,").unwrap(), ["a", "b", ""]);
    assert_eq!(split_line(",").unwrap(), ["", ""]);
    assert_eq!(split_line("").unwrap(), [""]);
    assert_eq!(split_line("a,,b").unwrap(), ["a", "", "b"]);
    assert_eq!(split_line(r#""x","#).unwrap(), ["x", ""]);
}

#[test]
fn summary_values() {
    assert_eq!(summarize(&[]), None);
    let s = summarize(&[4.0, 1.0, 3.0, 2.0]).unwrap();
    assert_eq!(s.count, 4);
    assert!(close(s.min, 1.0) && close(s.max, 4.0) && close(s.mean, 2.5));
    assert!(close(s.median, 2.5));
    assert!(close(s.stddev, (5.0f64 / 3.0).sqrt()));
    let odd = summarize(&[5.0, 1.0, 9.0]).unwrap();
    assert!(close(odd.median, 5.0));
    assert!(close(odd.stddev, 4.0));
    let one = summarize(&[7.5]).unwrap();
    assert_eq!(
        one,
        Stats {
            count: 1,
            min: 7.5,
            max: 7.5,
            mean: 7.5,
            median: 7.5,
            stddev: 0.0
        }
    );
}

const TEXT: &str = "name, price ,qty\n\"Bolt, large\",2.5,10\nnut,1.5,\n\nwasher, ,3\npin,4\n";

#[test]
fn column_by_trimmed_header() {
    let price = column_stats(TEXT, "price").unwrap().unwrap();
    assert_eq!(price.count, 3);
    assert!(close(price.mean, 8.0 / 3.0));
    assert!(close(price.median, 2.5));
    let qty = column_stats(TEXT, "qty").unwrap().unwrap();
    assert_eq!(qty.count, 2);
    assert!(close(qty.min, 3.0) && close(qty.max, 10.0));
}

#[test]
fn column_errors_with_line_numbers() {
    assert_eq!(column_stats("", "a"), Err(CsvError::NoHeader));
    assert_eq!(
        column_stats(TEXT, "cost"),
        Err(CsvError::UnknownColumn("cost".into()))
    );
    assert_eq!(
        column_stats("a,b\n1,2\n\n3,x y\n", "b"),
        Err(CsvError::BadNumber {
            line: 4,
            value: "x y".into()
        })
    );
    assert_eq!(
        column_stats("a\n1\n\"2\n", "a"),
        Err(CsvError::UnterminatedQuote { line: 3 })
    );
    assert_eq!(column_stats("a,b\n,\n", "a"), Ok(None));
}
