//! WebAssembly bridge for ferrous-quant's browser lab.
//!
//! Compiles the repository's UNMODIFIED `crates/quant-risk/src/lib.rs` into
//! WebAssembly via `#[path]` and runs synthetic backtests on its metrics:
//! - Sharpe ratio & max drawdown: `quant_risk::RollingStats`
//! - Historical VaR & CVaR: `quant_risk::historical_var` / `historical_cvar`
//!
//! The portfolio simulator is a transparent lab harness (documented in the page):
//! upstream `BacktestEngine` currently leaves max_drawdown/sharpe_ratio as TODO.
//! Cash earns 0% (risk-free rate is used only in Sharpe). Trades execute at close.

#[path = "../../../crates/quant-risk/src/lib.rs"]
#[allow(dead_code)]
mod quant_risk;

use rust_decimal::Decimal;
use std::cell::RefCell;

const MAX_DAYS: usize = 1260; // 5 trading years
const HEADER_LEN: usize = 24;

thread_local! {
    static OUT: RefCell<Vec<f64>> = RefCell::new(vec![0.0; HEADER_LEN + 3 * MAX_DAYS]);
}

struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        // xorshift64*
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn uniform(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64) / ((1u64 << 53) as f64)
    }
    fn normal(&mut self) -> f64 {
        let u1 = self.uniform().max(1e-12);
        let u2 = self.uniform();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
}

fn to_dec(x: f64) -> Decimal {
    Decimal::from_str_exact(&format!("{:.10}", x)).unwrap_or(Decimal::ZERO)
}

fn from_dec(d: Decimal) -> f64 {
    d.to_string().parse::<f64>().unwrap_or(0.0)
}

/// Generate deterministic synthetic daily closes for the given scenario.
fn make_prices(days: usize, drift: f64, vol: f64, scenario: u32, seed: u64) -> Vec<f64> {
    let mut rng = Rng(seed.max(1).wrapping_mul(0x9E3779B97F4A7C15));
    let sigma_d = vol.max(0.0001) / 252.0_f64.sqrt();
    let mu_d = (drift.max(-0.9)) / 252.0;
    let mut prices = Vec::with_capacity(days);
    let mut s: f64 = 100.0;
    prices.push(s);
    for t in 1..days {
        let mut m = mu_d;
        let mut sig = sigma_d;
        match scenario {
            0 => {
                // Crash & recovery: ~45% drawdown shock starting day 100
                if t >= 100 && t < 118 {
                    m -= 3.5 / 100.0;
                    sig *= 2.2;
                } else if t >= 118 && t < 160 {
                    m += 2.2 / 100.0;
                }
            }
            1 => {
                // Persistent bull trend with small pullbacks
                m = (drift.max(0.05) + 0.12) / 252.0;
            }
            2 => {
                // Sideways chop: mean-reverting price toward 100
                let pull = (100.0 / s).ln() * 0.08;
                s *= (pull + sigma_d * 0.8 * rng.normal()).exp();
                prices.push(s);
                continue;
            }
            3 => {
                // Bear slide: negative drift with occasional relief rallies
                m = -0.28 / 252.0;
                if t % 37 < 4 {
                    m += 0.005;
                }
            }
            _ => {}
        }
        s *= ((m - 0.5 * sig * sig) + sig * rng.normal()).exp();
        s = s.max(0.5);
        prices.push(s);
    }
    prices
}

struct Metrics {
    final_eq: f64,
    total_ret: f64,
    sharpe: f64,
    max_dd: f64,
    var_loss: f64,
    cvar_loss: f64,
    fees_paid: f64,
    trades: f64,
}

/// Simulate portfolio from target weights computed at close t-1 applied over day t.
/// Returns (metrics, daily portfolio returns, equity curve).
fn simulate(prices: &[f64], weights: &[f64], fee: f64, rf_annual: f64, pct: f64) -> (Metrics, Vec<f64>, Vec<f64>) {
    let n = prices.len();
    let mut equity = vec![10000.0_f64; n];
    // Initial position change at close of day 0 (w[0]) paid from initial capital
    let turn0 = weights[0].abs();
    let fee0 = equity[0] * fee * turn0;
    let mut fees_paid = fee0;
    let mut trades = if turn0 > 0.0 { 1.0 } else { 0.0 };
    equity[0] -= fee0;

    for t in 1..n {
        // Previous close target w[t-1] held over day t
        let w_hold = weights[t - 1];
        let asset_ret = prices[t] / prices[t - 1] - 1.0;
        let gross = equity[t - 1] * (1.0 + w_hold * asset_ret);
        let turn = (weights[t] - w_hold).abs();
        let f = gross * fee * turn;
        fees_paid += f;
        equity[t] = gross - f;
        if turn > 1e-9 {
            trades += 1.0;
        }
    }

    let returns: Vec<f64> = (1..n).map(|t| equity[t] / equity[t - 1] - 1.0).collect();
    let dec_rets: Vec<Decimal> = returns.iter().map(|&r| to_dec(r)).collect();
    let rf_daily = rf_annual / 252.0;

    let mut stats = quant_risk::RollingStats::new(dec_rets.len().max(1));
    for d in &dec_rets {
        stats.push(*d);
    }
    let sharpe = stats.sharpe_ratio(to_dec(rf_daily)).map(from_dec).unwrap_or(0.0);

    // quant-risk max_drawdown operates on a series of values (equity here)
    let mut eq_stats = quant_risk::RollingStats::new(equity.len());
    for &e in &equity {
        eq_stats.push(to_dec(e));
    }
    let max_dd = eq_stats.max_drawdown().map(from_dec).unwrap_or(0.0);

    // quant-risk returns return-quantiles (negative = loss); present losses as positive numbers
    let var_ret = quant_risk::historical_var(&dec_rets, pct).map(from_dec).unwrap_or(0.0);
    let cvar_ret = quant_risk::historical_cvar(&dec_rets, pct).map(from_dec).unwrap_or(0.0);
    let var_loss = (-var_ret).max(0.0);
    let cvar_loss = (-cvar_ret).max(0.0);

    let final_eq = *equity.last().unwrap_or(&0.0);
    let total_ret = final_eq / 10000.0 - 1.0;
    (Metrics { final_eq, total_ret, sharpe, max_dd, var_loss, cvar_loss, fees_paid, trades }, returns, equity)
}

fn ma_weights(prices: &[f64], fast: usize, slow: usize) -> Vec<f64> {
    let n = prices.len();
    let fast = fast.max(1).min(n);
    let slow = slow.max(fast).min(n);
    // Prefix sums for exact window averages
    let mut prefix = vec![0.0_f64; n + 1];
    for i in 0..n {
        prefix[i + 1] = prefix[i] + prices[i];
    }
    let mut out = vec![0.0_f64; n];
    for t in 0..n {
        if t + 1 < slow {
            out[t] = 0.0;
            continue;
        }
        let sf = prefix[t + 1] - prefix[t + 1 - fast];
        let ss = prefix[t + 1] - prefix[t + 1 - slow];
        out[t] = if sf / (fast as f64) > ss / (slow as f64) { 1.0 } else { 0.0 };
    }
    out
}

/// Run the lab from a 12-element f64 parameter array; returns pointer to output buffer.
///
/// Params: [seed, days, drift, vol, fee, fast, slow, rf_annual, percentile, scenario, _unused, _unused]
/// Output: HEADER_LEN scalars then 3 arrays of length `days`: prices, buy&hold equity, MA equity.
#[no_mangle]
pub extern "C" fn lab_run(params: *const f64, len: usize) -> *mut f64 {
    if params.is_null() || len < 9 {
        return std::ptr::null_mut();
    }
    let p = unsafe { std::slice::from_raw_parts(params, len) };
    let seed = p[0] as u64;
    let days = (p[1].max(60.0).min(MAX_DAYS as f64)) as usize;
    let drift = p[2];
    let vol = p[3].max(0.01);
    let fee = p[4].max(0.0);
    let fast = p[5].max(1.0) as usize;
    let slow = p[6].max(2.0) as usize;
    let rf = p[7];
    let pct = p[8].clamp(0.5, 0.995);
    let scenario = p.get(9).copied().unwrap_or(0.0).max(0.0) as u32;

    let prices = make_prices(days, drift, vol, scenario, seed);
    // Buy & hold: long from start
    let bh_w = vec![1.0_f64; days];
    let ma_w = ma_weights(&prices, fast, slow);

    let (bh_m, _, bh_eq) = simulate(&prices, &bh_w, fee, rf, pct);
    let (ma_m, _, ma_eq) = simulate(&prices, &ma_w, fee, rf, pct);

    OUT.with(|cell| {
        let mut buf = cell.borrow_mut();
        let need = HEADER_LEN + 3 * days;
        if buf.len() < need {
            buf.resize(need, 0.0);
        }
        buf[0] = days as f64;
        let mrows = [
            (1, &bh_m),
            (9, &ma_m),
        ];
        for (off, m) in mrows {
            buf[off] = m.final_eq;
            buf[off + 1] = m.total_ret;
            buf[off + 2] = m.sharpe;
            buf[off + 3] = m.max_dd;
            buf[off + 4] = m.var_loss;
            buf[off + 5] = m.cvar_loss;
            buf[off + 6] = m.fees_paid;
            buf[off + 7] = m.trades;
        }
        buf[17] = ma_m.total_ret - bh_m.total_ret;
        buf[18] = ma_m.sharpe - bh_m.sharpe;
        let base = HEADER_LEN;
        buf[base..base + days].copy_from_slice(&prices);
        buf[base + days..base + 2 * days].copy_from_slice(&bh_eq);
        buf[base + 2 * days..base + 3 * days].copy_from_slice(&ma_eq);
        buf.as_mut_ptr()
    })
}

/// Fixed scratch buffer helper so JS can hand inputs into linear memory.
#[no_mangle]
pub extern "C" fn lab_input_ptr() -> *mut f64 {
    static mut INPUT: [f64; 16] = [0.0; 16];
    core::ptr::addr_of_mut!(INPUT) as *mut f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buy_and_hold_matches_unlevered_price_return_minus_entry_fee() {
        let prices = vec![100.0, 110.0, 120.0, 130.0];
        let w = vec![1.0, 1.0, 1.0, 1.0];
        let (m, _, eq) = simulate(&prices, &w, 0.01, 0.0, 0.95);
        // Entry fee on 10,000 at day 0 -> 9900 invested; equity grows by 1.3x
        assert!((eq[0] - 9900.0).abs() < 1e-6);
        assert!((m.final_eq - 9900.0 * 1.3).abs() < 1e-3);
        assert!((m.trades - 1.0).abs() < 1e-9);
    }

    #[test]
    fn no_trade_means_zero_fees_and_zero_drawdown_on_flat_prices() {
        let prices = vec![100.0; 50];
        let w = vec![0.0; 50];
        let (m, _, _) = simulate(&prices, &w, 0.01, 0.0, 0.95);
        assert_eq!(m.fees_paid, 0.0);
        assert_eq!(m.max_dd, 0.0);
        assert_eq!(m.trades, 0.0);
    }

    #[test]
    fn fee_drag_reduces_return_and_var_is_positive_loss() {
        let prices: Vec<f64> = (0..120).map(|i| 100.0 + ((i % 7) as f64 - 3.0) * 4.0).collect();
        let w: Vec<f64> = (0..120).map(|i| if (i / 5) % 2 == 0 { 1.0 } else { 0.0 }).collect();
        let (m0, _, _) = simulate(&prices, &w, 0.0, 0.0, 0.95);
        let (m1, _, _) = simulate(&prices, &w, 0.002, 0.0, 0.95);
        assert!(m1.final_eq < m0.final_eq);
        assert!(m1.var_loss >= 0.0 && m1.cvar_loss >= m1.var_loss - 1e-9);
    }

    #[test]
    fn quant_risk_exact_call_verified() {
        // Cross-check quant_risk::historical_var directly on 1..=100
        let r: Vec<Decimal> = (1..=100).map(|i| Decimal::from(i)).collect();
        assert_eq!(quant_risk::historical_var(&r, 0.95), Some(Decimal::from(6)));
    }

    #[test]
    fn ma_weights_warmup_and_crossover() {
        let mut p = vec![100.0; 20];
        for x in &mut p[10..] {
            *x = 130.0;
        }
        let w = ma_weights(&p, 3, 5);
        assert_eq!(w[3], 0.0); // before slow warmup (t+1 < 5)
        assert_eq!(w[7], 0.0); // flat prices before t=10: SMA3 == SMA5 == 100 -> flat
        assert_eq!(w[10], 1.0); // SMA3 = 110 > SMA5 = 106 -> long
    }
}
