//! ISO currency codes.

use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// ISO 4217 currency code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Currency {
    /// US dollar.
    USD,
    /// Euro.
    EUR,
    /// Pound sterling.
    GBP,
    /// Japanese yen.
    JPY,
    /// Swiss franc.
    CHF,
    /// Canadian dollar.
    CAD,
    /// Australian dollar.
    AUD,
    /// Hong Kong dollar.
    HKD,
}

impl Currency {
    /// Three-letter ISO code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::USD => "USD",
            Self::EUR => "EUR",
            Self::GBP => "GBP",
            Self::JPY => "JPY",
            Self::CHF => "CHF",
            Self::CAD => "CAD",
            Self::AUD => "AUD",
            Self::HKD => "HKD",
        }
    }
}

impl std::fmt::Display for Currency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code())
    }
}

/// Error returned for an unknown currency code.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown currency code: {0}")]
pub struct CurrencyError(pub String);

impl FromStr for Currency {
    type Err = CurrencyError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_uppercase().as_str() {
            "USD" => Ok(Self::USD),
            "EUR" => Ok(Self::EUR),
            "GBP" => Ok(Self::GBP),
            "JPY" => Ok(Self::JPY),
            "CHF" => Ok(Self::CHF),
            "CAD" => Ok(Self::CAD),
            "AUD" => Ok(Self::AUD),
            "HKD" => Ok(Self::HKD),
            _ => Err(CurrencyError(s.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn currency_codes_roundtrip() {
        assert_eq!(Currency::USD.code(), "USD");
        assert_eq!("hkd".parse::<Currency>().unwrap(), Currency::HKD);
        assert!("XYZ".parse::<Currency>().is_err());
    }
}
