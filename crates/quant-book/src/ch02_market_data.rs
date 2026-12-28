//! Chapter 2: Modeling Market Data.

use anyhow::Result;
use quant_core::ohlcv::{Bar, TimeSeries};
use quant_core::symbol::{InstrumentType, Symbol};
use rust_decimal::Decimal;

fn main() -> Result<()> {
    println!("=== Chapter 2: Modeling Market Data ===\n");

    let sym = Symbol::new("AAPL", InstrumentType::Stock).exchange("SMART");
    println!(
        "Symbol: {sym} (type {:?}, exchange {:?})",
        sym.instrument_type, sym.exchange
    );

    let closes = [190, 191, 193, 192, 195, 196];
    let mut series = TimeSeries::new();
    for (i, c) in closes.iter().enumerate() {
        let d = Decimal::from(*c);
        let b = Bar::new(
            i as i64,
            d - Decimal::ONE,
            d + Decimal::ONE,
            d - Decimal::from(2),
            d,
            10_000,
        );
        println!(
            "Bar ts={}: close={} typical={}",
            b.timestamp,
            b.close,
            b.typical_price()
        );
        series.push(b);
    }

    println!("3-bar close windows:");
    for w in series.windows(3) {
        let cs: Vec<Decimal> = w.iter().map(|b| b.close).collect();
        println!("   {cs:?}");
    }
    Ok(())
}
