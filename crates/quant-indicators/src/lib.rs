//! Technical analysis indicators (`Sma`, `Ema`, `Rsi`, `BollingerBands`).
//!
//! Reconstructed from `quant-indicators/README.md` and the indicator contracts in
//! `docs/TEST_REPORT.md` (source `lib.rs` was never committed to git).

#![warn(missing_docs)]

use std::collections::VecDeque;

use quant_core::ohlcv::Bar;
use rust_decimal::Decimal;
use rust_decimal::MathematicalOps;

/// Uniform interface over streaming OHLCV indicators.
pub trait Indicator {
    /// Feed the next bar; returns the indicator value once warmed up.
    fn update(&mut self, bar: &Bar) -> Option<Decimal>;
    /// Latest value without feeding a new bar.
    fn value(&self) -> Option<Decimal>;
}

/// Simple Moving Average over a fixed number of bars' closes.
#[derive(Debug, Clone)]
pub struct Sma {
    period: usize,
    closes: VecDeque<Decimal>,
    sum: Decimal,
}

impl Sma {
    /// Create an SMA of `period` bars. Panics if `period == 0`.
    pub fn new(period: usize) -> Self {
        assert!(period > 0, "SMA period must be > 0");
        Self {
            period,
            closes: VecDeque::with_capacity(period),
            sum: Decimal::ZERO,
        }
    }

    /// Latest value.
    pub fn value(&self) -> Option<Decimal> {
        <Self as Indicator>::value(self)
    }

    /// Feed a bar and return SMA if ready.
    pub fn update(&mut self, bar: &Bar) -> Option<Decimal> {
        <Self as Indicator>::update(self, bar)
    }
}

impl Indicator for Sma {
    fn update(&mut self, bar: &Bar) -> Option<Decimal> {
        self.closes.push_back(bar.close);
        self.sum += bar.close;
        if self.closes.len() > self.period {
            if let Some(old) = self.closes.pop_front() {
                self.sum -= old;
            }
        }
        self.value()
    }

    fn value(&self) -> Option<Decimal> {
        if self.closes.len() == self.period {
            Some(self.sum / Decimal::from(self.period))
        } else {
            None
        }
    }
}

/// Exponential Moving Average (seeded with SMA of first `period` closes).
#[derive(Debug, Clone)]
pub struct Ema {
    period: usize,
    mult: Decimal,
    ema: Option<Decimal>,
    seed: Sma,
}

impl Ema {
    /// Create an EMA of `period` bars.
    pub fn new(period: usize) -> Self {
        assert!(period > 0, "EMA period must be > 0");
        Self {
            period,
            mult: Decimal::from(2) / Decimal::from(period + 1),
            ema: None,
            seed: Sma::new(period),
        }
    }

    /// Configured EMA period.
    pub fn period(&self) -> usize {
        self.period
    }

    /// Latest value.
    pub fn value(&self) -> Option<Decimal> {
        self.ema
    }

    /// Feed a bar and return EMA if ready.
    pub fn update(&mut self, bar: &Bar) -> Option<Decimal> {
        <Self as Indicator>::update(self, bar)
    }
}

impl Indicator for Ema {
    fn update(&mut self, bar: &Bar) -> Option<Decimal> {
        if self.ema.is_none() {
            if let Some(seed) = self.seed.update(bar) {
                self.ema = Some(seed);
            }
        } else if let Some(prev) = self.ema {
            self.ema = Some((bar.close - prev) * self.mult + prev);
        }
        self.ema
    }

    fn value(&self) -> Option<Decimal> {
        self.ema
    }
}

/// Relative Strength Index using Wilder's smoothing (0-100).
#[derive(Debug, Clone)]
pub struct Rsi {
    period: usize,
    prev_close: Option<Decimal>,
    avg_gain: Option<Decimal>,
    avg_loss: Option<Decimal>,
    seed_gains: Decimal,
    seed_losses: Decimal,
    seed_count: usize,
}

impl Rsi {
    /// Create an RSI with `period` (commonly 14).
    pub fn new(period: usize) -> Self {
        assert!(period > 0, "RSI period must be > 0");
        Self {
            period,
            prev_close: None,
            avg_gain: None,
            avg_loss: None,
            seed_gains: Decimal::ZERO,
            seed_losses: Decimal::ZERO,
            seed_count: 0,
        }
    }

    /// Latest RSI value.
    pub fn value(&self) -> Option<Decimal> {
        let (g, l) = (self.avg_gain?, self.avg_loss?);
        if l.is_zero() {
            return Some(if g.is_zero() {
                Decimal::from(50)
            } else {
                Decimal::from(100)
            });
        }
        let rs = g / l;
        Some(Decimal::from(100) - Decimal::from(100) / (Decimal::ONE + rs))
    }

    /// Feed a bar and return RSI once warm.
    pub fn update(&mut self, bar: &Bar) -> Option<Decimal> {
        <Self as Indicator>::update(self, bar)
    }
}

impl Indicator for Rsi {
    fn update(&mut self, bar: &Bar) -> Option<Decimal> {
        let prev = self.prev_close.replace(bar.close)?;
        let change = bar.close - prev;
        let gain = if change > Decimal::ZERO {
            change
        } else {
            Decimal::ZERO
        };
        let loss = if change < Decimal::ZERO {
            -change
        } else {
            Decimal::ZERO
        };
        let n = Decimal::from(self.period);
        match (self.avg_gain, self.avg_loss) {
            (Some(g), Some(l)) => {
                self.avg_gain = Some((g * (n - Decimal::ONE) + gain) / n);
                self.avg_loss = Some((l * (n - Decimal::ONE) + loss) / n);
            }
            _ => {
                self.seed_gains += gain;
                self.seed_losses += loss;
                self.seed_count += 1;
                if self.seed_count == self.period {
                    self.avg_gain = Some(self.seed_gains / n);
                    self.avg_loss = Some(self.seed_losses / n);
                }
            }
        }
        self.value()
    }

    fn value(&self) -> Option<Decimal> {
        Self::value(self)
    }
}

/// Bollinger Bands: SMA middle band +/- `k` population standard deviations.
#[derive(Debug, Clone)]
pub struct BollingerBands {
    period: usize,
    k: Decimal,
    closes: VecDeque<Decimal>,
}

impl BollingerBands {
    /// Create Bollinger Bands (`period` typically 20, `k` typically 2).
    pub fn new(period: usize, k: Decimal) -> Self {
        assert!(period > 0, "Bollinger period must be > 0");
        Self {
            period,
            k,
            closes: VecDeque::with_capacity(period),
        }
    }

    /// `(lower, middle, upper)` once warmed up.
    pub fn bands(&self) -> Option<(Decimal, Decimal, Decimal)> {
        if self.closes.len() != self.period {
            return None;
        }
        let n = Decimal::from(self.period);
        let mean = self.closes.iter().copied().sum::<Decimal>() / n;
        let var = self
            .closes
            .iter()
            .map(|c| (*c - mean) * (*c - mean))
            .sum::<Decimal>()
            / n;
        let std = var.sqrt().unwrap_or(Decimal::ZERO);
        Some((mean - self.k * std, mean, mean + self.k * std))
    }

    /// Middle band value (uniform `Indicator` interface).
    pub fn value(&self) -> Option<Decimal> {
        self.bands().map(|(_, m, _)| m)
    }

    /// Feed a bar and return middle band once warmed.
    pub fn update(&mut self, bar: &Bar) -> Option<Decimal> {
        <Self as Indicator>::update(self, bar)
    }
}

impl Indicator for BollingerBands {
    fn update(&mut self, bar: &Bar) -> Option<Decimal> {
        self.closes.push_back(bar.close);
        if self.closes.len() > self.period {
            self.closes.pop_front();
        }
        self.value()
    }

    fn value(&self) -> Option<Decimal> {
        Self::value(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bar(close: i64) -> Bar {
        let c = Decimal::from(close);
        Bar::new(0, c, c, c, c, 1)
    }

    #[test]
    fn sma_computes_average() {
        let mut sma = Sma::new(3);
        sma.update(&bar(10));
        sma.update(&bar(20));
        assert_eq!(sma.update(&bar(30)), Some(Decimal::from(20)));
        assert_eq!(sma.update(&bar(40)), Some(Decimal::from(30)));
    }

    #[test]
    fn sma_not_ready_until_full() {
        let mut sma = Sma::new(3);
        assert_eq!(sma.update(&bar(10)), None);
        assert_eq!(sma.update(&bar(20)), None);
    }

    #[test]
    fn ema_tracks_rising_prices() {
        let mut ema = Ema::new(3);
        for c in 10..=20 {
            ema.update(&bar(c));
        }
        assert!(ema.value().unwrap() > Decimal::from(17));
    }

    #[test]
    fn rsi_overbought() {
        let mut rsi = Rsi::new(14);
        for c in 10..=40 {
            rsi.update(&bar(c));
        }
        assert!(rsi.value().unwrap() > Decimal::from(70));
    }

    #[test]
    fn bollinger_bands_standard() {
        let mut bb = BollingerBands::new(20, Decimal::from(2));
        for _ in 0..19 {
            bb.update(&bar(100));
        }
        assert_eq!(bb.bands(), None);
        bb.update(&bar(100));
        let (lo, mid, hi) = bb.bands().unwrap();
        assert_eq!(mid, Decimal::from(100));
        assert!(lo < mid && mid < hi || lo == mid);
        bb.update(&bar(110));
        let (lo, mid, hi) = bb.bands().unwrap();
        assert!(lo < mid && mid < hi);
    }
}
