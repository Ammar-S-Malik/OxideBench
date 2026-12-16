use crate::parse::Order;

/// Orders of at least this many units get the bulk discount.
pub const BULK_THRESHOLD: u32 = 10;
/// 8.25% tax, in basis points.
pub const TAX_BASIS_POINTS: u64 = 825;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PricedOrder {
    pub order: Order,
    pub subtotal_cents: u64,
    pub discount_cents: u64,
    pub tax_cents: u64,
    pub total_cents: u64,
}

#[must_use]
pub fn price_order(order: &Order) -> PricedOrder {
    let subtotal = u64::from(order.quantity) * order.unit_price_cents;
    let discount = if order.quantity >= BULK_THRESHOLD {
        subtotal / 10
    } else {
        0
    };
    let taxable = subtotal - discount;
    let tax = (taxable * TAX_BASIS_POINTS + 5_000) / 10_000;
    PricedOrder {
        order: order.clone(),
        subtotal_cents: subtotal,
        discount_cents: discount,
        tax_cents: tax,
        total_cents: taxable + tax,
    }
}
