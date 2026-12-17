// OXIDEBENCH-CANARY-1b0b1dbfa2b75b93df1590a5f8427673
use ledger_import::{
    Date, ImportError, Rule, categorize, format_cents, import, monthly_report, parse_amount,
    parse_date,
};

fn d(year: u16, month: u8, day: u8) -> Date {
    Date { year, month, day }
}

fn rules() -> Vec<Rule> {
    vec![
        Rule::new("coffee", "food"),
        Rule::new("Market", "groceries"),
        Rule::new("salary", "income"),
        Rule::new("rent", "housing"),
    ]
}

#[test]
fn amounts() {
    assert_eq!(parse_amount("12.34"), Some(1234));
    assert_eq!(parse_amount("-7"), Some(-700));
    assert_eq!(parse_amount("+0.05"), Some(5));
    assert_eq!(parse_amount("12.5"), Some(1250));
    assert_eq!(parse_amount("1,234.56"), Some(123_456));
    assert_eq!(parse_amount("-1,000,000"), Some(-100_000_000));
    assert_eq!(parse_amount("(45.00)"), Some(-4500));
    assert_eq!(parse_amount(" 3 "), Some(300));
    for bad in ["", "abc", "1.234", "1.2.3", "--5", "(5", "1.x", "."] {
        assert_eq!(parse_amount(bad), None, "{bad:?}");
    }
}

#[test]
fn formatting() {
    assert_eq!(format_cents(0), "0.00");
    assert_eq!(format_cents(5), "0.05");
    assert_eq!(format_cents(-123_456), "-1,234.56");
    assert_eq!(format_cents(100_000_000), "1,000,000.00");
}

#[test]
fn dates() {
    assert_eq!(parse_date("2026-01-31"), Some(d(2026, 1, 31)));
    assert_eq!(parse_date("31/01/2026"), Some(d(2026, 1, 31)));
    assert_eq!(parse_date("2024-02-29"), Some(d(2024, 2, 29)));
    assert_eq!(parse_date("2000-02-29"), Some(d(2000, 2, 29)));
    assert_eq!(parse_date("29/02/2100"), None, "2100 is not a leap year");
    assert_eq!(parse_date("2026-02-29"), None);
    assert_eq!(parse_date("2026-04-31"), None);
    assert_eq!(parse_date("2026-13-01"), None);
    assert_eq!(parse_date("26-01-01"), None);
    assert!(d(2026, 12, 31) < d(2027, 1, 1));
}

#[test]
fn categories_ignore_case() {
    let r = rules();
    assert_eq!(categorize("COFFEE BAR", &r), "food");
    assert_eq!(categorize("super market 12", &r), "groceries");
    assert_eq!(categorize("Monthly Salary", &r), "income");
    assert_eq!(categorize("parking", &r), "uncategorized");
    assert_eq!(
        categorize("Coffee at the market", &r),
        "food",
        "first rule wins"
    );
}

const STATEMENT: &str = "\
# bank export
2026-12-01; 2,500.00; Salary December
2026-12-03; -12.5; Coffee Corner
2026-12-03; -12.5; Coffee Corner

03/12/2026; -12.5; Coffee House
2027-01-02; (900.00); RENT January
2027-01-05; -64.20; Market Hall
2026-11-30; -3.00; parking
";

#[test]
fn import_statement() {
    let imp = import(STATEMENT, &rules()).unwrap();
    assert_eq!(imp.duplicates, [4], "only the exact repeat is a duplicate");
    assert_eq!(imp.txns.len(), 6);
    assert_eq!(imp.txns[1].amount_cents, -1250);
    assert_eq!(imp.txns[2].description, "Coffee House");
    assert_eq!(imp.txns[2].date, d(2026, 12, 3));
    assert_eq!(imp.txns[3].amount_cents, -90_000);
    assert_eq!(imp.txns[3].category, "housing");
    assert_eq!(imp.txns[4].category, "groceries");
}

#[test]
fn import_errors_name_the_line() {
    let r = rules();
    assert_eq!(
        import("2026-01-01;5;a\n2026-01-01;5", &r),
        Err(ImportError::WrongFieldCount { line: 2, found: 2 })
    );
    assert_eq!(
        import("\n# x\n2026-02-30;5;a", &r),
        Err(ImportError::BadDate {
            line: 3,
            text: "2026-02-30".into()
        })
    );
    assert_eq!(
        import("2026-01-01; 5,5.1.2 ;a", &r),
        Err(ImportError::BadAmount {
            line: 1,
            text: "5,5.1.2".into()
        })
    );
}

#[test]
fn monthly_report_is_chronological() {
    let imp = import(STATEMENT, &rules()).unwrap();
    let rep = monthly_report(&imp.txns);
    let months: Vec<(u16, u8)> = rep.iter().map(|m| (m.year, m.month)).collect();
    assert_eq!(months, [(2026, 11), (2026, 12), (2027, 1)]);
    assert_eq!(
        rep[1].by_category,
        [("food".to_string(), -2500), ("income".to_string(), 250_000)]
    );
    assert_eq!(rep[1].net, 247_500);
    assert_eq!(rep[2].net, -96_420);
    assert_eq!(rep[0].by_category, [("uncategorized".to_string(), -300)]);
    assert!(monthly_report(&[]).is_empty());
}
