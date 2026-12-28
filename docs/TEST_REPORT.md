# Ferrous Quant — Comprehensive Test Report

**Report Date:** 2026-12-28 (supersedes the 2025-07-03 report)
**Verified Commit:** `main` (clippy-clean + Justfile repair commit; see git history)
**Verified Environment:** `myserver` (Fedora 44, x86_64), `rustc 1.100.1 (20ddd0171 2026-11-25)` (workspace MSRV `1.85`, edition `2024`, `resolver = "3"`)
**Test Command:** `CARGO_BUILD_JOBS=4 cargo test --workspace --locked`

> **Provenance note (important):** Commit `9d733eb` never committed 9 of the 10 crate `Cargo.toml` manifests, the `quant-patterns`/`quant-indicators` `lib.rs` roots, the `quant-core`/`quant-data`/`quant-cli` crates, or `quant-book` chapters 1–5. Those files were never in git history and were not recoverable from disk. Commit `240bd79` restored them by **reconstructing** missing sources from cross-crate API contracts, committed book chapter signatures, and this report. Consequently, the verified test counts below are lower than the historical figures in the pre-repair report — they reflect what is actually committed and passing today.

---

## Executive Summary

Ferrous Quant is a Rust quantitative finance workspace of 10 crates containing **4,605 lines of Rust** under `crates/` and **51 passing tests** (49 unit + 2 doc tests, 0 ignored, 0 failed).

### Key Metrics (Measured on `240bd79`)

| Metric | Value |
|--------|-------|
| Rust lines of code (`crates/**/*.rs`) | 4,605 |
| Unit Tests | 49 passed, 0 failed |
| Doc Tests | 2 passed, 0 failed, 0 ignored |
| Total Passing | **51** (100% of committed tests pass) |
| Integration Tests | 0 (no `tests/` directories committed) |
| E2E Tests | 0 (no `e2e` Cargo feature is defined — see §5) |
| Format Check | Clean (`just check` runs `cargo fmt --all -- --check` -> exit 0) |
| Clippy (`just check` = `cargo clippy --workspace --all-targets --all-features -- -D warnings`) | **Exit 0 — 0 code warnings, 0 manifest warnings** |
| Benchmarks | 0 committed (`just bench` verified exit 0, runs 0 benchmarks; `benches/` directories do not exist) |
| WASM Lab Check (`./tools/build_lab.sh`) | 7 native harness tests + 4-scenario Node WASM smoke test pass (`docs/assets/lab.wasm` 145,986 bytes) |

---

## 1. Test Results by Crate

### quant-core (Domain Primitives)

- **Unit Tests:** 10 passed, 0 failed (647 lines of Rust)
- **Doc Tests:** 0 passed, 0 failed, 0 ignored
- **Coverage Areas:** Price/Quantity newtypes, OHLCV bars, TimeSeries windows, Order lifecycle, Currency codes, Symbol metadata
- **Unit Test Names:**
  - `bar_fields_and_typical_price`, `currency_codes_roundtrip`, `order_terminal_states`, `price_rejects_nan_and_infinity`
  - `price_rejects_negative - should panic`, `quantity_addition_is_commutative`, `quantity_decimal_and_i64_conversions`, `remaining_quantity_and_limit`
  - `series_windows`, `symbol_with_exchange`

### quant-patterns (Design Patterns)

- **Unit Tests:** 23 passed, 0 failed (1879 lines of Rust)
- **Doc Tests:** 2 passed, 0 failed, 0 ignored
- **Coverage Areas:** 11 pattern modules in `quant-patterns` (`actor`, `builder`, `chain`, `command`, `observer`, `pipeline`, `repository`, `state`, `strategy`, `typestate`, `visitor`)
- **Unit Test Names:**
  - `actor_handle_is_cloneable`, `actor_processes_messages`, `build_limit_order_ok`, `build_market_order_ok`
  - `build_missing_limit_price_fails`, `build_missing_symbol_fails`, `build_unexpected_limit_price_for_market_fails`, `build_zero_quantity_fails`
  - `chain_approves_valid_order`, `command_bus_routes_to_handler`, `command_id_is_unique`, `composite_visitor_visits_children`
  - `detach_removes_observer`, `lifecycle_transitions`, `ma_crossover_generates_signals`, `max_notional_rejects_large_order`
  - `mean_reversion_buy_on_low_z`, `mean_reversion_sell_on_high_z`, `observable_notifies_all_observers`, `pipeline_chains_processors`
  - `registry_evaluates_multiple`, `repository_fetch_returns_matching_points`, `typestate_compile_time_safety`

### quant-indicators (Technical Analysis)

- **Unit Tests:** 5 passed, 0 failed (326 lines of Rust)
- **Doc Tests:** 0 passed, 0 failed, 0 ignored
- **Coverage Areas:** SMA, EMA, RSI (Wilder), Bollinger Bands via the `Indicator` trait
- **Unit Test Names:**
  - `bollinger_bands_standard`, `ema_tracks_rising_prices`, `rsi_overbought`, `sma_computes_average`
  - `sma_not_ready_until_full`

### quant-backtest (Event-Driven Engine)

- **Unit Tests:** 1 passed, 0 failed (263 lines of Rust)
- **Doc Tests:** 0 passed, 0 failed, 0 ignored
- **Coverage Areas:** Portfolio state, equity calculation, mark-to-market, buy-and-hold return
- **Unit Test Names:**
  - `buy_and_hold_generates_return`

### quant-risk (Risk Metrics)

- **Unit Tests:** 2 passed, 0 failed (147 lines of Rust)
- **Doc Tests:** 0 passed, 0 failed, 0 ignored
- **Coverage Areas:** Historical VaR, CVaR, Rolling Sharpe ratio, max drawdown
- **Unit Test Names:**
  - `rolling_mean_and_std`, `var_computes_percentile`

### quant-execution (Order Venue)

- **Unit Tests:** 1 passed, 0 failed (155 lines of Rust)
- **Doc Tests:** 0 passed, 0 failed, 0 ignored
- **Coverage Areas:** Paper venue simulation, fills, order status
- **Unit Test Names:**
  - `paper_venue_submits_and_fills`

### quant-ibkr (Interactive Brokers Client)

- **Unit Tests:** 3 passed, 0 failed (390 lines of Rust)
- **Doc Tests:** 0 passed, 0 failed, 0 ignored
- **Coverage Areas:** Config builder (paper/live), client status lifecycle
- **Unit Test Names:**
  - `client_status_lifecycle`, `config_builder`, `config_live_defaults`

### quant-data (Market Data Providers)

- **Unit Tests:** 3 passed, 0 failed (324 lines of Rust)
- **Doc Tests:** 0 passed, 0 failed, 0 ignored
- **Coverage Areas:** CSV parsing, in-memory range filtering, offline Yahoo Finance JSON parsing (null candles skipped)
- **Unit Test Names:**
  - `csv_parses_rows`, `in_memory_filters_range`, `yahoo_json_parses_and_skips_nulls`

### quant-book (Educational Examples)

- **Unit Tests:** 0 passed, 0 failed (302 lines of Rust)
- **Tests:** 0 inline unit tests (binary-only examples crate; 302 lines of Rust)
- **Binaries:** 6 runnable binaries (`ch01_design_patterns` … `ch06_ibkr_integration`), all verified with `cargo run -p quant-book --bin <name>`

### quant-cli (Command-Line Interface)

- **Unit Tests:** 1 passed, 0 failed (155 lines of Rust)
- **Doc Tests:** 0 passed, 0 failed, 0 ignored
- **Coverage Areas:** `ferrous-quant-cli` subcommand parsing (`sma`, `risk`, `demo-backtest`) via `clap`
- **Unit Test Names:**
  - `cli_parses_subcommands`
---

## 2. Testing Methodology

### 2.1 Unit Testing: Contract-First

Unit tests live inline under `#[cfg(test)] mod tests` so trait contracts and domain invariants are checked next to their implementations.

- Panic/invariant checks validate `Price` rejects negative, NaN, and infinite values (`price_rejects_negative`, `price_rejects_nan_and_infinity`).
- Type conversions and arithmetic invariants are checked for `Quantity` and `Currency`.
- Tests use `#[tokio::test]` for async components (actor pattern, paper execution venue).

### 2.2 Property-Based Testing

`proptest` is configured in `quant-core` for algebraic invariants on `Quantity` (e.g. commutativity: `a + b == b + a` in `quantity_addition_is_commutative`).

### 2.3 Design Pattern Validation

`quant-patterns` currently provides **11 pattern modules** (plus typestate/order lifecycle support), each tested against a financial use case:

| Module | Test examples |
|--------|---------------|
| `builder` | `build_market_order_ok`, `build_missing_symbol_fails`, `build_zero_quantity_fails` |
| `strategy` | `ma_crossover_generates_signals`, `mean_reversion_buy_on_low_z`, `mean_reversion_sell_on_high_z` |
| `observer` | `observable_notifies_all_observers`, `detach_removes_observer` |
| `command` | `command_bus_routes_to_handler`, `command_id_is_unique` |
| `typestate` | `typestate_compile_time_safety` |
| `pipeline` | `pipeline_chains_processors` |
| `actor` | `actor_processes_messages`, `actor_handle_is_cloneable` |
| `chain` | `chain_approves_valid_order`, `max_notional_rejects_large_order` |
| `repository` | `repository_fetch_returns_matching_points` |
| `state` | `lifecycle_transitions`, `registry_evaluates_multiple` |
| `visitor` | `composite_visitor_visits_children` |

Two doc tests in `quant-patterns/src/builder.rs` also pass.

### 2.4 Risk Metrics Validation: Historical Simulation and Sign Convention

`quant-risk` implements historical VaR and CVaR following the historical-simulation approach discussed in **Jorion's "Value at Risk" (3rd ed., 2007)**, computed in `rust_decimal::Decimal` on **signed simple returns** (e.g. `-0.03` = −3%, `0.02` = +2%).

**Exact code behavior (`crates/quant-risk/src/lib.rs`):**

- **`historical_var(returns, α)`** (`α ∈ (0, 1)`):
  1. Sort returns ascending.
  2. Compute zero-based index `idx = floor((1 − α) × N)`, clamped to `N − 1`.
  3. Return `sorted[idx]` — a **SIGNED return quantile** in the `(1 − α)` tail.
     Negative values represent losses (e.g. `-0.03` = 3% loss). For a **non-negative loss magnitude**, callers use `(-var).max(Decimal::ZERO)` — not a bare negation, because a strong market's lower quantile can be a positive return.
  4. Returns `None` if `returns` is empty or `α` is outside `(0, 1)`.
- **`historical_cvar(returns, α)`**: returns the arithmetic mean of **all returns `≤ historical_var(returns, α)`** (also a signed return; negative = average tail loss).
- **Unit test note:** `var_computes_percentile` passes positive values `1..=100` (`α = 0.95`, `idx = floor(5.0) = 5` → value `6`) purely to test index selection on an ascending array. It is not a loss-magnitude assertion.
- **`RollingStats`:**
  - `mean()` / `std()`: window mean and population standard deviation.
  - `sharpe_ratio(risk_free_rate)`: `(mean − risk_free_rate) / std × √252` (annualized from **daily** returns; `risk_free_rate` must therefore be the **daily** risk-free rate, e.g. annual rate ÷ 252). Returns `None` when `std == 0`.
  - `max_drawdown()`: max over window of `(peak − value) / peak`, returned as a **fraction** (`0.05` = 5%). Feed **equity or price levels** — pushing raw returns produces meaningless ratios when returns cross zero (this was fixed in the `ch05_risk_management` example, which now compounds returns into an equity curve before calling `max_drawdown()`).

**Worked example** (the 15 daily returns in `ch05_risk_management.rs`):

| Metric | α = 0.95 | α = 0.90 |
|--------|----------|----------|
| `historical_var` (signed return) | `-0.04` | `-0.03` |
| `historical_cvar` (signed tail mean) | `-0.04` | `-0.035` |
| Loss magnitude `(-x).max(0)` | VaR `0.04` (4%), CVaR `0.04` (4%) | VaR `0.03` (3%), CVaR `0.035` (3.5%) |

At `α = 0.90`, `floor(0.10 × 15) = 1` → second-smallest return `-0.03`; returns `≤ -0.03` are `[-0.04, -0.03]`, whose mean is `-0.035`.

**WebAssembly lab:** `tools/lab-wasm` includes `crates/quant-risk/src/lib.rs` via `#[path]` without modifying it, runs `RollingStats::max_drawdown` over portfolio equity and `sharpe_ratio` with daily risk-free rate = annual ÷ 252, and converts VaR/CVaR signed return quantiles to positive loss magnitudes with `(-x).max(0)` in the harness. `docs/index.html` documents this explicitly.

### 2.5 Backtesting: Event-Driven Simulation

`quant-backtest` uses an event-driven loop with end-of-bar mark-to-market (`buy_and_hold_generates_return` validates mark-to-market equity after price appreciation). Chapter 4 (`ch04_backtesting`) runs an SMA-crossover strategy end-to-end.

---

## 3. Code Quality Metrics

### Formatting
- `cargo fmt --all` applied and verified via `just check` (`cargo fmt --all -- --check` exits 0).

### Clippy Analysis (`just check`)
`just check` runs:
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
```
- **Result:** **exit code 0, 0 warnings, 0 errors** (verified with `just 1.59.0` on `myserver`).
- All previously reported clippy/code/manifest warnings were cleaned up in the clippy + Justfile maintenance commit:
  - `matches!` macro in `OrderStatus::can_transition_to`, `std::ptr::addr_eq` in observer `detach`, type alias for `RiskChain` closure list, `addr_eq` + `Decimal::from` method reference in tests.
  - Missing doc comments added to `quant-execution` `Rejected.reason` and `quant-ibkr` `OrderRejected` fields; unused test import moved into `#[cfg(test)] mod tests`; `Ema::period()` getter added and test `bar` helper scoped inside `mod tests`.
  - `quant-book` ch03 now actually feeds bars into `BollingerBands` via `Indicator::update(&mut bb, &b)` (previously `bb` was never updated so Bollinger bands never printed — this also resolves the `unused_mut` warning and makes the chapter demonstrate all four indicators).
  - Unused manifest dependencies removed from `quant-book` (`quant-data`, `quant-execution`, `tracing-subscriber`) and 12 now-unused entries removed from root `[workspace.dependencies]` (`axum`, `criterion`, `crossbeam`, `indexmap`, `mockall`, `num-traits`, `statrs`, `tokio-util`, `toml`, plus the 3 entries orphaned by `quant-book`). `Cargo.lock` updated accordingly.
- Note: this cleanup also removed the unused `criterion` workspace dependency. To add real benchmarks later, re-add `criterion` to `[workspace.dependencies]` with a `[[bench]]` harness entry.

---

## 4. Benchmarks

No `benches/` directories or `[[bench]]` targets exist in the committed workspace. `just bench` (`cargo bench --workspace`) was verified to exit 0: it compiles release-mode test/bench harnesses and executes **0 benchmarks** (and would currently rebuild the release target tree on a cold cache, taking ~3 minutes with `CARGO_BUILD_JOBS=4`). The pre-repair report listed 4 criterion suites (`bench_patterns`, `bench_indicators`, `bench_backtest`, `bench_risk`) that were never committed.

---

## 5. CI/CD and Task Runner Reality

- **No `.github/workflows/ci.yml` is committed** (`.github/` does not exist in the repo), and GitHub Actions is disabled account-wide on `kevincouton`'s repositories. Local verification uses the Justfile and direct cargo commands.
- **`just` is installed on `myserver`** via `dnf` (`just 1.59.0`).
- **`Justfile` was rewritten and verified by executing recipes** (with `CARGO_BUILD_JOBS=4`):

| Recipe / Command | Verified result |
|------------------|-----------------|
| `just --list` / `just --summary` | Parses cleanly (previous `coverage` indentation syntax error fixed) |
| `just check` | Exit 0 — `cargo fmt --all -- --check` and clippy `--all-targets --all-features -D warnings` both clean |
| `just test` | Exit 0 — 51 tests passing (49 unit + 2 doc) |
| `just build` | Exit 0 |
| `just docs` | Exit 0 (`--open` removed so it is headless-safe on `myserver`) |
| `just bench` | Exit 0 — runs 0 benchmarks |
| `just e2e` | Exit 0 — prints a clear notice that no `e2e` tests or Cargo feature are committed yet |
| `just book-chapter <1-6>` and `just book-chapter ch05_risk_management` | Exit 0 for all 6 by number and by binary name (old hardcoded `design_patterns` suffix bug fixed) |
| `just coverage` | Guarded preflight: checks `cargo llvm-cov --version` and prints install instructions if missing (not run on `myserver`; `cargo-llvm-cov` not installed there — also note `cargo-llvm-cov` nested-run hazard from `rustmetrics` incident) |
| `just podman-up` (default paths) | Fails preflight cleanly with exit 1 and an actionable message because `deploy/compose.yml` is not committed; accepts `COMPOSE_FILE` / `DOCKERFILE` env overrides for `podman-up/down/logs` and `podman-build` |

- Direct `cargo test --workspace --features e2e` still fails (feature does not exist); use `just e2e` or `just test` instead.

---

## 6. Local Run & Verification Commands (Verified Working)

```bash
# Recommended: Justfile gates (both exit 0)
just check    # fmt --check + clippy --all-targets --all-features -D warnings (0 warnings)
just test     # 49 unit + 2 doc tests passing

# Direct cargo equivalents (locked builds)
CARGO_BUILD_JOBS=4 cargo test --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings

# Book chapters via just or cargo
just book-chapter 1
cargo run -q -p quant-book --bin ch01_design_patterns

# CLI help and demo backtest
cargo run -q -p quant-cli --bin ferrous-quant-cli -- --help
cargo run -q -p quant-cli --bin ferrous-quant-cli -- demo-backtest

# Build and smoke-test the WebAssembly lab against quant-risk
./tools/build_lab.sh
```

---

## 7. Recommended Next Steps (Priority Order)

1. **Review reconstructed APIs** against original design intent (`quant-core` types, `quant-data` providers, `quant-indicators`, reconstructed pattern modules).
2. ~~Clean clippy warnings and fix `Justfile`~~ — **DONE** (`just check` passes with `-D warnings` at 0 warnings; `Justfile` rewritten and recipes verified). Remaining hygiene: either commit `deploy/` (compose + Dockerfile) and `docs/TESTING.md` or remove stale references to them from README/`Justfile` defaults; define a real `e2e` feature + ignored integration tests if IB Gateway E2E is desired.
4. **Expand unit/property tests** toward the pre-repair coverage (especially `quant-core` order transitions, `quant-risk` VaR/CVaR edge cases such as negative-only vs positive-only series, and `quant-backtest`).
5. **Add real integration tests and benchmarks** under `tests/` and `benches/` before documenting them as present.

---

## 8. References

- Jorion, P. (2007). *Value at Risk: The New Benchmark for Managing Financial Risk* (3rd ed.). McGraw-Hill. (Sign convention note: Jorion defines VaR as a positive loss number; Ferrous Quant's `historical_var` returns the signed return quantile, so callers convert via `(-var).max(0)`.)
- [Proptest Book](https://altsysrq.github.io/proptest-book/)
- [Rust By Example: Testing](https://doc.rust-lang.org/rust-by-example/testing/unit_testing.html)

---

## Appendix A: Aggregate Test Summary (`cargo test --workspace --locked`, exit 0)

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Running unittests src/lib.rs)
Running unittests src/ch01_design_patterns.rs)
Running unittests src/ch02_market_data.rs)
Running unittests src/ch03_technical_indicators.rs)
Running unittests src/ch04_backtesting.rs)
Running unittests src/ch05_risk_management.rs)
Running unittests src/ch06_ibkr_integration.rs)
Running unittests src/main.rs)
Running unittests src/lib.rs)
Running unittests src/lib.rs)
Running unittests src/lib.rs)
Running unittests src/lib.rs)
Running unittests src/lib.rs)
Running unittests src/lib.rs)
Running unittests src/lib.rs)
Doc-tests quant_backtest
Doc-tests quant_core
Doc-tests quant_data
Doc-tests quant_execution
Doc-tests quant_ibkr
Doc-tests quant_indicators
Doc-tests quant_patterns
Doc-tests quant_risk
```
