//! OHLCV bars and generic time series containers.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// One OHLCV candle/bar. Timestamps are Unix epoch seconds (or caller-chosen i64 units).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bar {
    /// Bar timestamp.
    pub timestamp: i64,
    /// Open price.
    pub open: Decimal,
    /// High price.
    pub high: Decimal,
    /// Low price.
    pub low: Decimal,
    /// Close price.
    pub close: Decimal,
    /// Traded volume.
    pub volume: i64,
}

impl Bar {
    /// Construct a bar from its OHLCV fields.
    pub fn new(
        timestamp: i64,
        open: Decimal,
        high: Decimal,
        low: Decimal,
        close: Decimal,
        volume: i64,
    ) -> Self {
        Self {
            timestamp,
            open,
            high,
            low,
            close,
            volume,
        }
    }

    /// Typical price `(high + low + close) / 3`.
    pub fn typical_price(&self) -> Decimal {
        (self.high + self.low + self.close) / Decimal::from(3)
    }
}

/// Ordered series with materialized sliding windows (no self-referential iterator).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TimeSeries<T> {
    items: Vec<T>,
}

impl<T> TimeSeries<T> {
    /// Empty series.
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    /// Append an item.
    pub fn push(&mut self, item: T) {
        self.items.push(item);
    }

    /// Number of items.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether the series is empty.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Borrow the underlying slice.
    pub fn as_slice(&self) -> &[T] {
        &self.items
    }
}

impl<T: Clone> TimeSeries<T> {
    /// Materialized sliding windows of length `size` (`None` behavior: fewer than
    /// `size` items yields an empty iterator). Returns owned `Vec`s per window to
    /// avoid self-referential iterator lifetimes.
    pub fn windows(&self, size: usize) -> std::vec::IntoIter<Vec<T>> {
        if size == 0 || size > self.items.len() {
            return Vec::new().into_iter();
        }
        (0..=self.items.len() - size)
            .map(|i| self.items[i..i + size].to_vec())
            .collect::<Vec<_>>()
            .into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn series_windows() {
        let mut s = TimeSeries::new();
        for i in 1..=5 {
            s.push(i);
        }
        let w: Vec<Vec<i32>> = s.windows(3).collect();
        assert_eq!(w, vec![vec![1, 2, 3], vec![2, 3, 4], vec![3, 4, 5]]);
        assert_eq!(s.windows(0).count(), 0);
        assert_eq!(s.windows(10).count(), 0);
    }

    #[test]
    fn bar_fields_and_typical_price() {
        let b = Bar::new(
            10,
            Decimal::from(10),
            Decimal::from(20),
            Decimal::from(5),
            Decimal::from(17),
            100,
        );
        assert_eq!(b.close, Decimal::from(17));
        assert_eq!(b.typical_price(), Decimal::from(14));
    }
}
