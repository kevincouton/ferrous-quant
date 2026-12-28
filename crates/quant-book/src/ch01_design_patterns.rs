//! Chapter 1: Design Patterns in Financial Systems.

use std::sync::Arc;

use anyhow::Result;
use quant_patterns::builder::{Builder, OrderBuilder, OrderType, Side};
use quant_patterns::chain::RiskChain;
use quant_patterns::observer::{InMemoryObservable, Observable, Observer, TickEvent};
use quant_patterns::strategy::{
    MarketContext, MovingAverageCrossover, Strategy as PatternStrategy,
};

#[derive(Debug)]
struct PrintObserver;

impl Observer<TickEvent> for PrintObserver {
    fn on_event(&self, event: &TickEvent) {
        println!("   Observer saw tick: {event:?}");
    }
}

fn main() -> Result<()> {
    println!("=== Chapter 1: Design Patterns in Financial Systems ===\n");

    println!("1. Builder pattern");
    match OrderBuilder::new()
        .symbol("AAPL")
        .quantity(100)
        .side(Side::Buy)
        .order_type(OrderType::Market)
        .build()
    {
        Ok(order) => println!(
            "   Built market order: {} {} @ market",
            order.quantity(),
            order.symbol()
        ),
        Err(e) => println!("   Build error: {e}"),
    }

    println!("2. Chain of Responsibility (risk checks)");
    let chain = RiskChain::new().add("max-notional", |n| {
        if n <= 50_000.0 {
            Ok(())
        } else {
            Err("exceeds max notional".into())
        }
    });
    println!(
        "   $10,000 order approved: {}",
        chain.approve(10_000.0).is_ok()
    );
    println!(
        "   $80,000 order approved: {}",
        chain.approve(80_000.0).is_ok()
    );

    println!("3. Strategy pattern (MA crossover)");
    let ma = MovingAverageCrossover::new(2, 3);
    for (i, p) in [10.0, 10.5, 11.0, 11.5, 10.0, 9.5].iter().enumerate() {
        let ctx = MarketContext {
            price: *p,
            volume: 10_000.0,
            timestamp: i as i64,
        };
        println!("   price {p} -> {:?}", ma.evaluate(&ctx));
    }

    println!("4. Observer pattern");
    let mut observable = InMemoryObservable::<TickEvent>::new();
    observable.attach(Arc::new(PrintObserver));
    observable.notify(&TickEvent {
        symbol: "AAPL".into(),
        bid: 190.0,
        ask: 190.02,
        last: 190.01,
        size: 100,
        timestamp: 1_700_000_000_000_000_000,
    });

    println!("\nChapter 1 complete!");
    Ok(())
}
