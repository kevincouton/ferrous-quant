//! Chapter 4: Event-Driven Backtesting.

use anyhow::Result;
use quant_backtest::{BacktestConfig, BacktestEngine, Portfolio, Signal, Strategy};
use quant_core::ohlcv::Bar;
use quant_indicators::Sma;
use rust_decimal::Decimal;

struct SmaCross {
    fast: Sma,
    slow: Sma,
}

impl Strategy for SmaCross {
    fn name(&self) -> &str {
        "SMA(3,8) Cross"
    }
    fn on_bar(&mut self, bar: &Bar, portfolio: &Portfolio) -> Signal {
        let f = self.fast.update(bar);
        let s = self.slow.update(bar);
        match (f, s) {
            (Some(f), Some(s)) if f > s && portfolio.is_flat() => Signal::Long,
            (Some(f), Some(s)) if f < s && !portfolio.is_flat() => Signal::Flat,
            _ => Signal::Hold,
        }
    }
    fn reset(&mut self) {
        self.fast = Sma::new(3);
        self.slow = Sma::new(8);
    }
}

fn main() -> Result<()> {
    println!("=== Chapter 4: Event-Driven Backtesting ===\n");
    let closes = [
        100, 101, 100, 99, 102, 108, 112, 115, 118, 116, 114, 117, 122, 126,
    ];
    let bars: Vec<Bar> = closes
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let d = Decimal::from(*c);
            Bar::new(i as i64, d, d, d, d, 1000)
        })
        .collect();

    let mut engine = BacktestEngine::new(BacktestConfig::default());
    let mut strategy = SmaCross {
        fast: Sma::new(3),
        slow: Sma::new(8),
    };
    let result = engine.run(&mut strategy, &bars);
    println!("Strategy: {}", strategy.name());
    println!("Initial cash: {}", BacktestConfig::default().initial_cash);
    println!("Final equity: {}", result.final_equity);
    println!("Trades: {}", result.trade_count);
    Ok(())
}
