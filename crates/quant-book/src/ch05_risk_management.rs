//! Chapter 5: Risk Metrics and Portfolio Theory.

use anyhow::Result;
use quant_risk::{RollingStats, historical_cvar, historical_var};
use rust_decimal::Decimal;
use std::str::FromStr;

fn main() -> Result<()> {
    println!("=== Chapter 5: Risk Metrics ===\n");

    let raw = [
        "-0.03", "0.01", "0.02", "-0.01", "0.015", "-0.04", "0.01", "0.005", "-0.02", "0.01",
        "0.03", "-0.012", "0.008", "0.02", "-0.015",
    ];
    let returns: Vec<Decimal> = raw.iter().map(|s| Decimal::from_str(s).unwrap()).collect();

    // historical_var / historical_cvar return SIGNED return quantiles (negative = loss).
    let var = historical_var(&returns, 0.95).unwrap();
    let cvar = historical_cvar(&returns, 0.95).unwrap();
    println!(
        "95% VaR return quantile: {var} (loss magnitude: {})",
        (-var).max(Decimal::ZERO)
    );
    println!(
        "95% CVaR tail mean: {cvar} (loss magnitude: {})",
        (-cvar).max(Decimal::ZERO)
    );

    let mut stats = RollingStats::new(5);
    let mut equity_stats = RollingStats::new(5);
    let mut equity = Decimal::ONE;
    let one = Decimal::ONE;
    for r in &returns {
        stats.push(*r);
        equity *= one + *r;
        equity_stats.push(equity);
        if let (Some(mean), Some(sharpe)) = (stats.mean(), stats.sharpe_ratio(Decimal::ZERO)) {
            let max_dd = equity_stats.max_drawdown().unwrap_or(Decimal::ZERO);
            println!(
                "window mean={mean:.4}, annualized Sharpe={sharpe:.3}, maxDD={:.2}%",
                max_dd * Decimal::from(100)
            );
        }
    }
    Ok(())
}
