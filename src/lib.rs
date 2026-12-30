// in lib.rs
pub mod fees;
pub mod order;
pub mod order_book;
pub mod ticks;

// Re-export main types for easier use
pub use fees::{FeeSchedule, FEE_DECIMALS, MAX_RATE_DECIMALS};
pub use order::{Fill, Order, OrderId, OrderSide, OrderType};
pub use order_book::{OrderBook, MAX_FEES_COLLECTED, MAX_QUANTITY_DECIMALS, MAX_SIDE_VOLUME};
pub use ticks::Tick;

// Compile and run the README's example as a doctest
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
