//! Core domain primitives for quantitative finance: prices, quantities, symbols,
//! OHLCV bars, time series, currencies, and orders.
//!
//! Reconstructed module roots/manifests based on the public contracts used across
//! `quant-backtest`, `quant-execution`, `quant-ibkr` and `docs/TEST_REPORT.md`
//! (original manifests were never committed to git).

#![warn(missing_docs)]

pub mod currency;
pub mod ohlcv;
pub mod order;
pub mod price;
pub mod symbol;

pub use currency::Currency;
pub use ohlcv::{Bar, TimeSeries};
pub use order::{Order, OrderSide, OrderStatus, OrderType};
pub use price::{Price, Quantity};
pub use symbol::{InstrumentType, Symbol};
