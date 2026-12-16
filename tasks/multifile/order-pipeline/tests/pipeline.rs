// OXIDEBENCH-CANARY-8a462c7960c94282954b5bfc1b6e9836
use order_pipeline::{Order, ParseError, format_cents, parse_orders, price_order, summarize};

fn order(customer: &str, quantity: u32, unit_price_cents: u64) -> Order {
    Order {
        id: 1,
        customer: customer.into(),
        sku: "X".into(),
        quantity,
        unit_price_cents,
    }
}

#[test]
fn parses_fields_with_spaces() {
    let orders = parse_orders("7, ana , A1, 2, 150\n").unwrap();
    assert_eq!(
        orders,
        vec![Order {
            id: 7,
            customer: "ana".into(),
            sku: "A1".into(),
            quantity: 2,
            unit_price_cents: 150,
        }]
    );
}

#[test]
fn skips_blank_and_comment_lines() {
    let input = "# header\n\n  # indented comment\n1,bo,Z9,1,99\n   \n";
    let orders = parse_orders(input).unwrap();
    assert_eq!(orders.len(), 1);
    assert_eq!(orders[0].customer, "bo");
}

#[test]
fn errors_use_one_based_line_numbers() {
    let input = "# comment\n1,ana,A,1,100\n\n2,bo,B,lots,100\n";
    let err = parse_orders(input).unwrap_err();
    assert_eq!(err.line, 4);
    assert!(err.reason.contains("quantity"), "{}", err.reason);

    let err = parse_orders("1,ana,A,1").unwrap_err();
    assert_eq!(
        err,
        ParseError {
            line: 1,
            reason: "expected 5 fields, found 4".into()
        }
    );
    assert_eq!(parse_orders("x\n1, ,A,1,1").unwrap_err().line, 1);
    assert_eq!(parse_orders("1,ana,A,1,1\n2, ,A,1,1").unwrap_err().line, 2);
}

#[test]
fn bulk_discount_starts_at_ten() {
    let p = price_order(&order("a", 9, 1000));
    assert_eq!(p.discount_cents, 0);
    let p = price_order(&order("a", 10, 1000));
    assert_eq!(p.subtotal_cents, 10_000);
    assert_eq!(p.discount_cents, 1_000);
    let p = price_order(&order("a", 11, 333));
    assert_eq!(p.subtotal_cents, 3_663);
    assert_eq!(p.discount_cents, 366);
}

#[test]
fn tax_is_on_the_discounted_amount_rounded_half_up() {
    // 10 x $10.00 = $100.00, minus 10% = $90.00, tax 8.25% = $7.425 -> $7.43
    let p = price_order(&order("a", 10, 1000));
    assert_eq!(p.tax_cents, 743);
    assert_eq!(p.total_cents, 9_743);
    // 1 x $1.00: tax $0.0825 -> $0.08
    let p = price_order(&order("a", 1, 100));
    assert_eq!(p.tax_cents, 8);
    assert_eq!(p.total_cents, 108);
    // 2 x $1.30 = $2.60: tax $0.2145 -> $0.21
    assert_eq!(price_order(&order("a", 2, 130)).tax_cents, 21);
    // $0.00
    assert_eq!(price_order(&order("a", 0, 500)).total_cents, 0);
}

#[test]
fn summary_and_tie_break() {
    let priced: Vec<_> = [
        order("zoe", 1, 1000),
        order("amy", 1, 1000),
        order("max", 1, 500),
    ]
    .iter()
    .map(price_order)
    .collect();
    let s = summarize(&priced);
    assert_eq!(s.orders, 3);
    assert_eq!(s.total_cents, 1083 + 1083 + 541);
    assert_eq!(s.by_customer["amy"], 1083);
    assert_eq!(s.top_customer.as_deref(), Some("amy"));
}

#[test]
fn summary_of_nothing() {
    let s = summarize(&[]);
    assert_eq!(s.orders, 0);
    assert_eq!(s.top_customer, None);
}

#[test]
fn formats_cents() {
    assert_eq!(format_cents(1205), "$12.05");
    assert_eq!(format_cents(5), "$0.05");
    assert_eq!(format_cents(0), "$0.00");
    assert_eq!(format_cents(123_456_789), "$1234567.89");
}

#[test]
fn end_to_end() {
    let input =
        "# id,customer,sku,qty,price\n1, ana, A1, 10, 250\n2,bo,B2,1,999\n3 ,ana,C3,3,100\n";
    let priced: Vec<_> = parse_orders(input)
        .unwrap()
        .iter()
        .map(price_order)
        .collect();
    // ana: 10 x 250 = 2500 - 250 = 2250 + 186 (185.625) = 2436; 3 x 100 = 300 + 25 (24.75) = 325
    // bo: 999 + 82 (82.4175) = 1081
    let s = summarize(&priced);
    assert_eq!(s.by_customer["ana"], 2436 + 325);
    assert_eq!(s.by_customer["bo"], 1081);
    assert_eq!(s.top_customer.as_deref(), Some("ana"));
    assert_eq!(format_cents(s.total_cents), "$38.42");
}
