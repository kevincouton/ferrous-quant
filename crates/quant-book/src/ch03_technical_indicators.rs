//! Chapter 3: Technical Indicator Implementations.

use anyhow::Result;
use quant_core::ohlcv::Bar;
use quant_indicators::{BollingerBands, Ema, Indicator, Rsi, Sma};
use rust_decimal::Decimal;

fn main() -> Result<()> {
    println!("=== Chapter 3: Technical Indicators ===\n");

    let mut sma = Sma::new(5);
    let mut ema = Ema::new(5);
    let mut rsi = Rsi::new(14);
    let mut bb = BollingerBands::new(20, Decimal::from(2));

    for i in 1..=40 {
        let c = Decimal::from(100 + (i % 7) * 2);
        let b = Bar::new(i, c, c + Decimal::ONE, c - Decimal::ONE, c, 1000);
        if let Some(v) = Indicator::update(&mut sma, &b) {
            if i <= 8 {
                println!("SMA(5) bar {i}: {v}");
            }
        }
        let _ = ema.update(&b);
        let _ = rsi.update(&b);
        let _ = Indicator::update(&mut bb, &b);
        if let Some((lo, mid, hi)) = bb.bands() {
            if i >= 38 {
                println!("Bollinger bar {i}: lower={lo:.2} mid={mid:.2} upper={hi:.2}");
            }
        }
    }
    println!("Final EMA: {:?}, Final RSI: {:?}", ema.value(), rsi.value());
    Ok(())
}
