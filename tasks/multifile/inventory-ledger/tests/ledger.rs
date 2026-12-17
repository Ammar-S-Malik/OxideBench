// OXIDEBENCH-CANARY-010128a099290d19e13cd16e1ddcb526
use inventory_ledger::{BadAmount, Ledger, LedgerError, Money, Stock, render};

fn m(s: &str) -> Money {
    s.parse().unwrap()
}

#[test]
fn parses_amounts() {
    assert_eq!(m("7"), Money(700));
    assert_eq!(m("12.5"), Money(1250));
    assert_eq!(m("12.05"), Money(1205));
    assert_eq!(m("-3.10"), Money(-310));
    assert_eq!(m("0.5"), Money(50));
    for bad in ["", "-", "1.", ".5", "1.234", "1,5", "abc", "1.5x", "--1"] {
        assert_eq!(
            bad.parse::<Money>(),
            Err(BadAmount(bad.to_owned())),
            "{bad}"
        );
    }
}

#[test]
fn displays_amounts() {
    assert_eq!(Money(1250).to_string(), "12.50");
    assert_eq!(Money(5).to_string(), "0.05");
    assert_eq!(Money(-50).to_string(), "-0.50");
    assert_eq!(Money(-150).to_string(), "-1.50");
    assert_eq!(Money(0).to_string(), "0.00");
}

#[test]
fn average_cost_rounds_half_up() {
    let mut l = Ledger::new();
    l.receive("bolt", 1, m("1.00"));
    l.receive("bolt", 2, m("2.00"));
    assert_eq!(
        l.stock("bolt"),
        Some(Stock {
            quantity: 3,
            avg_cost: Money(167)
        })
    );
    l.receive("nut", 1, m("0.01"));
    l.receive("nut", 1, m("0.02"));
    assert_eq!(l.stock("nut").unwrap().avg_cost, Money(2));
    l.receive("washer", 4, m("0.10"));
    assert_eq!(l.stock("washer").unwrap().avg_cost, Money(10));
}

#[test]
fn shipping() {
    let mut l = Ledger::new();
    l.receive("bolt", 5, m("2.00"));
    assert_eq!(
        l.ship("bolt", 2),
        Ok(Stock {
            quantity: 3,
            avg_cost: Money(200)
        })
    );
    assert_eq!(
        l.ship("bolt", 4),
        Err(LedgerError::Insufficient {
            sku: "bolt".into(),
            have: 3,
            want: 4
        })
    );
    assert_eq!(
        l.ship("bolt", 3),
        Ok(Stock {
            quantity: 0,
            avg_cost: Money(200)
        })
    );
    assert_eq!(
        l.ship("gear", 1),
        Err(LedgerError::UnknownSku("gear".into()))
    );
    assert_eq!(l.value("bolt"), Money(0));
}

#[test]
fn report_order_and_total() {
    let mut l = Ledger::new();
    l.receive("bolt", 10, m("0.25"));
    l.receive("gear", 2, m("4.00"));
    l.receive("axle", 1, m("2.50"));
    l.receive("cog", 5, m("0.50"));
    l.receive("pin", 3, m("1"));
    l.ship("pin", 3).unwrap();
    assert_eq!(
        render(&l),
        "gear: 2 @ 4.00 = 8.00\naxle: 1 @ 2.50 = 2.50\nbolt: 10 @ 0.25 = 2.50\ncog: 5 @ 0.50 = 2.50\ntotal: 15.50\n"
    );
    assert_eq!(render(&Ledger::new()), "total: 0.00\n");
}
