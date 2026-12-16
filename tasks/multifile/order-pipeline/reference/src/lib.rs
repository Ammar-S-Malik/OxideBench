//! Reads orders from CSV text, prices them and summarizes the result.

pub mod parse;
pub mod pricing;
pub mod report;

pub use parse::{Order, ParseError, parse_orders};
pub use pricing::{PricedOrder, price_order};
pub use report::{Summary, format_cents, summarize};
