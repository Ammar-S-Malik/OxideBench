#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub id: u32,
    pub customer: String,
    pub sku: String,
    pub quantity: u32,
    pub unit_price_cents: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    /// 1-based line number in the input.
    pub line: usize,
    pub reason: String,
}

pub fn parse_orders(input: &str) -> Result<Vec<Order>, ParseError> {
    let mut orders = Vec::new();
    for (index, line) in input.lines().enumerate() {
        let line_no = index + 1;
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = trimmed.split(',').map(str::trim).collect();
        let &[id, customer, sku, quantity, price] = fields.as_slice() else {
            return Err(ParseError {
                line: line_no,
                reason: format!("expected 5 fields, found {}", fields.len()),
            });
        };
        let err = |what: &str| ParseError {
            line: line_no,
            reason: format!("invalid {what}"),
        };
        if customer.is_empty() {
            return Err(err("customer"));
        }
        orders.push(Order {
            id: id.parse().map_err(|_| err("id"))?,
            customer: customer.to_string(),
            sku: sku.to_string(),
            quantity: quantity.parse().map_err(|_| err("quantity"))?,
            unit_price_cents: price.parse().map_err(|_| err("unit price"))?,
        });
    }
    Ok(orders)
}
