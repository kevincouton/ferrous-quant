//! Price and quantity newtypes with domain invariants.

use std::ops::{Add, Sub};
use std::str::FromStr;

use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use serde::{Deserialize, Serialize};

/// Strictly non-negative price newtype.
///
/// `Price::new` panics on negative or non-finite values so invalid prices cannot
/// enter calculations unnoticed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Price(Decimal);

impl Price {
    /// Construct a price from an `f64`. Panics if negative, NaN, or infinite.
    pub fn new(value: f64) -> Self {
        assert!(
            value.is_finite() && value >= 0.0,
            "Price must be finite and non-negative, got {value}"
        );
        Self(Decimal::from_str(&value.to_string()).expect("finite f64 converts to Decimal"))
    }

    /// Construct a price from a `Decimal`. Panics if negative.
    pub fn from_decimal(value: Decimal) -> Self {
        assert!(value >= Decimal::ZERO, "Price cannot be negative: {value}");
        Self(value)
    }

    /// Inner decimal value.
    pub fn decimal(self) -> Decimal {
        self.0
    }
}

impl std::fmt::Display for Price {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for Price {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let d = Decimal::from_str(s).map_err(|e| e.to_string())?;
        if d < Decimal::ZERO {
            return Err(format!("negative price: {s}"));
        }
        Ok(Self(d))
    }
}

/// Signed quantity newtype (negative quantities represent short positions).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Quantity(Decimal);

impl Quantity {
    /// Construct a quantity from a decimal (negative allowed for shorts).
    pub const fn from_decimal(value: Decimal) -> Self {
        Self(value)
    }

    /// Construct a whole-number quantity.
    pub fn from_i64(value: i64) -> Self {
        Self(Decimal::from(value))
    }

    /// Inner decimal value.
    pub fn decimal(self) -> Decimal {
        self.0
    }

    /// Quantity truncated to an integer (`0` only on overflow).
    pub fn to_i64(self) -> i64 {
        self.0.to_i64().unwrap_or(0)
    }

    /// Whether the quantity is zero.
    pub fn is_zero(self) -> bool {
        self.0.is_zero()
    }
}

impl Add for Quantity {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0)
    }
}

impl Sub for Quantity {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self(self.0 - rhs.0)
    }
}

impl std::fmt::Display for Quantity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    #[should_panic]
    fn price_rejects_negative() {
        let _ = Price::new(-1.0);
    }

    #[test]
    fn price_rejects_nan_and_infinity() {
        assert!(std::panic::catch_unwind(|| Price::new(f64::NAN)).is_err());
        assert!(std::panic::catch_unwind(|| Price::new(f64::INFINITY)).is_err());
    }

    #[test]
    fn quantity_decimal_and_i64_conversions() {
        assert_eq!(
            Quantity::from_decimal(Decimal::new(1505, 2)).decimal(),
            Decimal::new(1505, 2)
        );
        assert_eq!(Quantity::from_i64(100).to_i64(), 100);
        assert_eq!(
            Quantity::from_i64(-5) + Quantity::from_i64(5),
            Quantity::from_i64(0)
        );
    }

    proptest! {
        #[test]
        fn quantity_addition_is_commutative(a in -1_000_000i64..1_000_000, b in -1_000_000i64..1_000_000) {
            prop_assert_eq!(Quantity::from_i64(a) + Quantity::from_i64(b), Quantity::from_i64(b) + Quantity::from_i64(a));
        }
    }
}
