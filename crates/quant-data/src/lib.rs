//! Market data provider abstractions (`MarketDataProvider`), Yahoo Finance chart
//! client, CSV parser, and in-memory test provider.
//!
//! Reconstructed from `README.md` provider table and `docs/TEST_REPORT.md` (the
//! original crate sources were never committed to git).

#![warn(missing_docs)]

use std::collections::HashMap;
use std::str::FromStr;
use std::sync::RwLock;

use quant_core::ohlcv::Bar;
use quant_core::symbol::Symbol;
use rust_decimal::Decimal;

/// Error type for market data operations.
#[derive(Debug, thiserror::Error)]
pub enum DataError {
    /// HTTP transport failure.
    #[error("HTTP error: {0}")]
    Http(String),
    /// Payload parsing failure.
    #[error("parse error: {0}")]
    Parse(String),
    /// Symbol has no data.
    #[error("no data for symbol: {0}")]
    NotFound(String),
}

/// Async source of historical OHLCV bars.
#[async_trait::async_trait]
pub trait MarketDataProvider: Send + Sync {
    /// Human-readable provider name.
    fn name(&self) -> &str;
    /// Fetch bars for `symbol` within `[start, end)` Unix epoch seconds.
    async fn historical_bars(
        &self,
        symbol: &Symbol,
        start: i64,
        end: i64,
    ) -> Result<Vec<Bar>, DataError>;
}

impl std::fmt::Debug for dyn MarketDataProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MarketDataProvider")
            .field("name", &self.name())
            .finish()
    }
}

/// Yahoo Finance chart v8 provider.
#[derive(Debug)]
pub struct YahooFinanceProvider {
    client: reqwest::Client,
    base_url: String,
}

impl Default for YahooFinanceProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl YahooFinanceProvider {
    /// Provider with default Yahoo endpoint and JSON user-agent client.
    pub fn new() -> Self {
        Self::with_base_url("https://query1.finance.yahoo.com")
    }

    /// Provider with custom base URL (useful for tests/mocks).
    pub fn with_base_url(base_url: impl Into<String>) -> Self {
        let client = reqwest::Client::builder()
            .user_agent("ferrous-quant/0.1 (+https://github.com/kevincouton/ferrous-quant)")
            .build()
            .expect("reqwest client builder with default config succeeds");
        Self {
            client,
            base_url: base_url.into(),
        }
    }

    /// Parse a Yahoo chart v8 JSON response body into bars (skips null OHLC entries).
    pub fn parse_chart_response(&self, body: &str) -> Result<Vec<Bar>, DataError> {
        let v: serde_json::Value =
            serde_json::from_str(body).map_err(|e| DataError::Parse(e.to_string()))?;
        let result = &v["chart"]["result"][0];
        if result.is_null() {
            return Err(DataError::NotFound("empty chart result".into()));
        }
        let timestamps = result["timestamp"]
            .as_array()
            .ok_or_else(|| DataError::Parse("missing timestamps array".into()))?;
        let quote = &result["indicators"]["quote"][0];
        let field = |key: &str| -> Result<&Vec<serde_json::Value>, DataError> {
            quote[key]
                .as_array()
                .ok_or_else(|| DataError::Parse(format!("missing quote array {key}")))
        };
        let opens = field("open")?;
        let highs = field("high")?;
        let lows = field("low")?;
        let closes = field("close")?;
        let vols = field("volume")?;
        let to_dec = |x: &serde_json::Value| -> Option<Decimal> {
            if x.is_null() {
                None
            } else {
                Decimal::from_str(&x.to_string()).ok()
            }
        };
        let mut bars = Vec::new();
        for (i, ts) in timestamps.iter().enumerate() {
            let (Some(o), Some(h), Some(l), Some(c)) = (
                opens.get(i).and_then(to_dec),
                highs.get(i).and_then(to_dec),
                lows.get(i).and_then(to_dec),
                closes.get(i).and_then(to_dec),
            ) else {
                continue;
            };
            let ts_i64 = ts.as_i64().unwrap_or(0);
            let vol = vols.get(i).and_then(|v| v.as_i64()).unwrap_or(0);
            bars.push(Bar::new(ts_i64, o, h, l, c, vol));
        }
        Ok(bars)
    }
}

#[async_trait::async_trait]
impl MarketDataProvider for YahooFinanceProvider {
    fn name(&self) -> &str {
        "Yahoo Finance"
    }

    async fn historical_bars(
        &self,
        symbol: &Symbol,
        start: i64,
        end: i64,
    ) -> Result<Vec<Bar>, DataError> {
        let url = format!(
            "{}/v8/finance/chart/{}?period1={start}&period2={end}&interval=1d",
            self.base_url, symbol.ticker
        );
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| DataError::Http(e.to_string()))?;
        if !resp.status().is_success() {
            return Err(DataError::Http(format!("status {}", resp.status())));
        }
        let text = resp
            .text()
            .await
            .map_err(|e| DataError::Http(e.to_string()))?;
        self.parse_chart_response(&text)
    }
}

/// Simple CSV parser for `timestamp,open,high,low,close,volume` rows (with header).
#[derive(Debug, Default)]
pub struct CsvProvider;

impl CsvProvider {
    /// Parse CSV text into bars.
    pub fn parse(content: &str) -> Result<Vec<Bar>, DataError> {
        let mut bars = Vec::new();
        for (lineno, line) in content.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if lineno == 0 && line.to_ascii_lowercase().starts_with("timestamp") {
                continue;
            }
            let parts: Vec<&str> = line.split(',').map(str::trim).collect();
            if parts.len() < 6 {
                return Err(DataError::Parse(format!(
                    "line {lineno}: expected 6 columns"
                )));
            }
            let ts: i64 = parts[0]
                .parse()
                .map_err(|_| DataError::Parse(format!("line {lineno}: bad timestamp")))?;
            let parse_d =
                |s: &str| Decimal::from_str(s).map_err(|e| DataError::Parse(e.to_string()));
            let vol: i64 = parts[5]
                .parse()
                .map_err(|_| DataError::Parse(format!("line {lineno}: bad volume")))?;
            bars.push(Bar::new(
                ts,
                parse_d(parts[1])?,
                parse_d(parts[2])?,
                parse_d(parts[3])?,
                parse_d(parts[4])?,
                vol,
            ));
        }
        Ok(bars)
    }
}

#[async_trait::async_trait]
impl MarketDataProvider for CsvProvider {
    fn name(&self) -> &str {
        "CSV"
    }

    async fn historical_bars(
        &self,
        _symbol: &Symbol,
        _start: i64,
        _end: i64,
    ) -> Result<Vec<Bar>, DataError> {
        Ok(Vec::new())
    }
}

/// In-memory provider for fixtures and tests.
#[derive(Debug, Default)]
pub struct InMemoryProvider {
    bars: RwLock<HashMap<String, Vec<Bar>>>,
}

impl InMemoryProvider {
    /// Create empty store.
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert or replace bars for a ticker symbol.
    pub fn insert_bars(&self, ticker: impl Into<String>, mut bars: Vec<Bar>) {
        bars.sort_by_key(|b| b.timestamp);
        self.bars
            .write()
            .expect("rwlock not poisoned")
            .insert(ticker.into(), bars);
    }
}

#[async_trait::async_trait]
impl MarketDataProvider for InMemoryProvider {
    fn name(&self) -> &str {
        "InMemory"
    }

    async fn historical_bars(
        &self,
        symbol: &Symbol,
        start: i64,
        end: i64,
    ) -> Result<Vec<Bar>, DataError> {
        let map = self.bars.read().expect("rwlock not poisoned");
        let all = map
            .get(&symbol.ticker)
            .ok_or_else(|| DataError::NotFound(symbol.ticker.clone()))?;
        Ok(all
            .iter()
            .copied()
            .filter(|b| b.timestamp >= start && b.timestamp < end)
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quant_core::symbol::InstrumentType;

    #[test]
    fn yahoo_json_parses_and_skips_nulls() {
        let body = r#"{
          "chart": { "result": [{
            "timestamp": [1700000000, 1700086400],
            "indicators": { "quote": [{
              "open": [100.5, null], "high": [101.0, null],
              "low": [99.5, null], "close": [100.8, null], "volume": [1200, null]
            }] }
          }], "error": null }
        }"#;
        let p = YahooFinanceProvider::new();
        let bars = p.parse_chart_response(body).unwrap();
        assert_eq!(bars.len(), 1);
        assert_eq!(bars[0].timestamp, 1700000000);
        assert_eq!(bars[0].close, Decimal::new(1008, 1));
    }

    #[test]
    fn csv_parses_rows() {
        let csv = "timestamp,open,high,low,close,volume
1,10,11,9,10.5,100
2,10.5,12,10,11.5,200
";
        let bars = CsvProvider::parse(csv).unwrap();
        assert_eq!(bars.len(), 2);
        assert_eq!(bars[1].close, Decimal::new(115, 1));
        assert!(
            CsvProvider::parse(
                "bad,line
"
            )
            .is_err()
        );
    }

    #[tokio::test]
    async fn in_memory_filters_range() {
        let p = InMemoryProvider::new();
        let c = Decimal::from(10);
        p.insert_bars(
            "AAPL",
            vec![Bar::new(10, c, c, c, c, 1), Bar::new(20, c, c, c, c, 1)],
        );
        let sym = Symbol::new("AAPL", InstrumentType::Stock);
        let got = p.historical_bars(&sym, 0, 15).await.unwrap();
        assert_eq!(got.len(), 1);
        let dbg = format!("{:?}", (&p as &dyn MarketDataProvider));
        assert!(dbg.contains("InMemory"));
    }
}
