//! Tracks stock and average cost per SKU, and reports its value.

pub mod ledger;
pub mod money;
pub mod report;

pub use ledger::{Ledger, LedgerError, Stock};
pub use money::{BadAmount, Money};
pub use report::render;
