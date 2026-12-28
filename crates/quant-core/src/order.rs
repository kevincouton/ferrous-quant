//! Orders, sides, types, and state machine statuses.

use chrono::Utc;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::price::{Price, Quantity};
use crate::symbol::Symbol;

/// Buy or sell direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OrderSide {
    /// Buy.
    Buy,
    /// Sell.
    Sell,
}

impl std::fmt::Display for OrderSide {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Buy => f.write_str("BUY"),
            Self::Sell => f.write_str("SELL"),
        }
    }
}

/// Order type (market or limit).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrderType {
    /// Market order.
    Market,
    /// Limit order.
    Limit,
}

/// Order lifecycle status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrderStatus {
    /// Created locally, not yet sent.
    Pending,
    /// Sent to venue.
    Submitted,
    /// Partially filled.
    PartiallyFilled,
    /// Fully filled (terminal).
    Filled,
    /// Cancelled (terminal).
    Cancelled,
    /// Rejected by venue (terminal).
    Rejected,
}

impl OrderStatus {
    /// Whether no further transitions are allowed.
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Filled | Self::Cancelled | Self::Rejected)
    }

    fn can_transition_to(self, next: Self) -> bool {
        if self == next {
            return true;
        }
        match (self, next) {
            (Self::Pending, Self::Submitted | Self::Cancelled | Self::Rejected) => true,
            (
                Self::Submitted,
                Self::PartiallyFilled | Self::Filled | Self::Cancelled | Self::Rejected,
            ) => true,
            (Self::PartiallyFilled, Self::Filled | Self::Cancelled) => true,
            _ => false,
        }
    }
}

/// Order with tracked fill state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Order {
    /// Client-assigned unique order ID.
    pub client_order_id: String,
    /// Instrument.
    pub symbol: Symbol,
    /// Buy or sell.
    pub side: OrderSide,
    /// Order type.
    pub order_type: OrderType,
    /// Requested quantity.
    pub quantity: Quantity,
    /// Limit price (for limit orders).
    pub limit_price: Option<Price>,
    /// Filled quantity so far.
    pub filled_quantity: Quantity,
    /// Average fill price, if any fill occurred.
    pub avg_fill_price: Option<Price>,
    /// Current status.
    pub status: OrderStatus,
    /// Creation timestamp in epoch milliseconds.
    pub created_at: i64,
}

impl Order {
    /// Create a market order.
    pub fn market(
        client_order_id: impl Into<String>,
        symbol: Symbol,
        side: OrderSide,
        quantity: Quantity,
    ) -> Self {
        Self {
            client_order_id: client_order_id.into(),
            symbol,
            side,
            order_type: OrderType::Market,
            quantity,
            limit_price: None,
            filled_quantity: Quantity::from_decimal(Decimal::ZERO),
            avg_fill_price: None,
            status: OrderStatus::Pending,
            created_at: Utc::now().timestamp_millis(),
        }
    }

    /// Create a limit order.
    pub fn limit(
        client_order_id: impl Into<String>,
        symbol: Symbol,
        side: OrderSide,
        quantity: Quantity,
        limit_price: Price,
    ) -> Self {
        Self {
            order_type: OrderType::Limit,
            limit_price: Some(limit_price),
            ..Self::market(client_order_id, symbol, side, quantity)
        }
    }

    /// Whether completely filled.
    pub fn is_filled(&self) -> bool {
        self.status == OrderStatus::Filled
            || (!self.quantity.is_zero() && self.filled_quantity >= self.quantity)
    }

    /// Whether the order is in a terminal state.
    pub fn is_terminal(&self) -> bool {
        self.status.is_terminal()
    }

    /// Remaining unfilled quantity (floored at zero).
    pub fn remaining_quantity(&self) -> Quantity {
        Quantity::from_decimal(
            (self.quantity.decimal() - self.filled_quantity.decimal()).max(Decimal::ZERO),
        )
    }

    /// Attempt a state transition; invalid transitions leave status unchanged and return false.
    pub fn transition_to(&mut self, next: OrderStatus) -> bool {
        if self.status.can_transition_to(next) {
            self.status = next;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::symbol::InstrumentType;

    fn sym() -> Symbol {
        Symbol::new("AAPL", InstrumentType::Stock)
    }

    #[test]
    fn order_terminal_states() {
        let mut o = Order::market("O1", sym(), OrderSide::Buy, Quantity::from_i64(10));
        assert!(o.transition_to(OrderStatus::Submitted));
        assert!(o.transition_to(OrderStatus::Filled));
        assert!(o.is_terminal());
        assert!(!o.transition_to(OrderStatus::Cancelled));
        assert!(OrderStatus::Rejected.is_terminal());
    }

    #[test]
    fn remaining_quantity_and_limit() {
        let mut o = Order::limit(
            "O2",
            sym(),
            OrderSide::Sell,
            Quantity::from_i64(10),
            Price::new(200.0),
        );
        assert_eq!(o.remaining_quantity(), Quantity::from_i64(10));
        o.filled_quantity = Quantity::from_i64(4);
        assert_eq!(o.remaining_quantity(), Quantity::from_i64(6));
    }
}
