//! `ferrous-quant-cli` — CLI over indicators, risk metrics, and backtesting.

use std::str::FromStr;

use anyhow::Result;
use clap::{Parser, Subcommand};
use quant_backtest::{BacktestConfig, BacktestEngine, Portfolio, Signal, Strategy};
use quant_core::ohlcv::Bar;
use quant_indicators::Sma;
use quant_risk::{historical_cvar, historical_var};
use rust_decimal::Decimal;

#[derive(Debug, Parser)]
#[command(
    name = "ferrous-quant-cli",
    about = "Quantitative finance utilities (ferrous-quant)"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Compute Simple Moving Average over a comma-separated close series.
    Sma {
        /// Window length.
        #[arg(short, long)]
        period: usize,
        /// Comma-separated decimal closes, e.g. `10,11,12,13`.
        #[arg(short, long)]
        values: String,
    },
    /// Compute historical VaR and CVaR over a comma-separated return series (decimal or percent like 2%).
    Risk {
        /// Confidence level in (0, 1), e.g. `0.95`.
        #[arg(short, long, default_value = "0.95")]
        confidence: f64,
        /// Comma-separated returns, e.g. `-0.02,0.01,0.03`.
        #[arg(short, long, allow_hyphen_values = true)]
        values: String,
    },
    /// Run a demo SMA-crossover backtest over deterministic synthetic bars.
    DemoBacktest,
}

fn parse_decimals(raw: &str) -> Result<Vec<Decimal>> {
    raw.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| Ok(Decimal::from_str(s)?))
        .collect()
}

struct Momentum {
    sma: Sma,
}

impl Strategy for Momentum {
    fn name(&self) -> &str {
        "MomentumAboveSma"
    }
    fn on_bar(&mut self, bar: &Bar, portfolio: &Portfolio) -> Signal {
        let above = self.sma.update(bar).map(|s| bar.close > s).unwrap_or(false);
        match (above, portfolio.is_flat()) {
            (true, true) => Signal::Long,
            (false, false) => Signal::Flat,
            _ => Signal::Hold,
        }
    }
    fn reset(&mut self) {
        self.sma = Sma::new(3);
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Sma { period, values } => {
            let mut sma = Sma::new(period);
            let mut last = None;
            for s in parse_decimals(&values)? {
                let c = Decimal::from(s);
                last = sma.update(&Bar::new(0, c, c, c, c, 1));
            }
            match last {
                Some(v) => println!("{v}"),
                None => println!("not enough data (need {period} values)"),
            }
        }
        Commands::Risk { confidence, values } => {
            let returns = parse_decimals(&values)?;
            let var = historical_var(&returns, confidence);
            let cvar = historical_cvar(&returns, confidence);
            println!("confidence: {confidence}");
            println!("VaR (signed return quantile): {var:?}");
            println!("CVaR (signed tail mean): {cvar:?}");
            if let (Some(v), Some(c)) = (var, cvar) {
                println!(
                    "Loss magnitude estimate (VaR/CVaR): {} / {}",
                    (-v).max(Decimal::ZERO),
                    (-c).max(Decimal::ZERO)
                );
            }
        }
        Commands::DemoBacktest => {
            let closes = [100, 102, 101, 105, 110, 112, 108, 106, 109, 115, 118, 120];
            let bars: Vec<Bar> = closes
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    let d = Decimal::from(*c);
                    Bar::new(i as i64, d, d, d, d, 1000)
                })
                .collect();
            let mut engine = BacktestEngine::new(BacktestConfig::default());
            let mut strat = Momentum { sma: Sma::new(3) };
            let res = engine.run(&mut strat, &bars);
            println!("Strategy: {}", Strategy::name(&strat));
            println!("Final equity: {}", res.final_equity);
            println!("Total return: {}", res.total_return);
            println!("Trades: {}", res.trade_count);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_parses_subcommands() {
        let cli = Cli::try_parse_from([
            "ferrous-quant-cli",
            "sma",
            "--period",
            "3",
            "--values",
            "1,2,3,4",
        ])
        .unwrap();
        match cli.command {
            Commands::Sma { period, values } => {
                assert_eq!(period, 3);
                assert_eq!(parse_decimals(&values).unwrap().len(), 4);
            }
            _ => panic!("expected Sma"),
        }
        assert!(Cli::try_parse_from(["ferrous-quant-cli", "demo-backtest"]).is_ok());
        assert!(
            Cli::try_parse_from(["ferrous-quant-cli", "risk", "--values", "-0.01,0.02"]).is_ok()
        );
    }
}
