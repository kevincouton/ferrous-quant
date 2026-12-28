//! Instrument symbols and metadata.

use serde::{Deserialize, Serialize};

/// Asset class of an instrument.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InstrumentType {
    /// Equity.
    Stock,
    /// Exchange-traded fund.
    Etf,
    /// Futures contract.
    Future,
    /// Options contract.
    Option,
    /// Foreign exchange pair.
    Forex,
    /// Cryptocurrency.
    Crypto,
    /// Index.
    Index,
    /// Bond.
    Bond,
}

/// Tradable instrument identifier with optional exchange metadata.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Symbol {
    /// Ticker symbol, e.g. `AAPL`.
    pub ticker: String,
    /// Instrument asset class.
    pub instrument_type: InstrumentType,
    /// Optional primary exchange (e.g. `SMART`, `XNAS`).
    pub exchange: Option<String>,
}

impl Symbol {
    /// Create a symbol without exchange metadata.
    pub fn new(ticker: impl Into<String>, instrument_type: InstrumentType) -> Self {
        Self {
            ticker: ticker.into(),
            instrument_type,
            exchange: None,
        }
    }

    /// Builder method attaching an exchange code.
    pub fn exchange(mut self, exchange: impl Into<String>) -> Self {
        self.exchange = Some(exchange.into());
        self
    }
}

impl std::fmt::Display for Symbol {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.exchange {
            Some(ex) => write!(f, "{}.{}", self.ticker, ex),
            None => f.write_str(&self.ticker),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn symbol_with_exchange() {
        let s = Symbol::new("AAPL", InstrumentType::Stock).exchange("SMART");
        assert_eq!(s.exchange.as_deref(), Some("SMART"));
        assert_eq!(s.to_string(), "AAPL.SMART");
        let plain = Symbol::new("EURUSD", InstrumentType::Forex);
        assert_eq!(plain.to_string(), "EURUSD");
    }
}
