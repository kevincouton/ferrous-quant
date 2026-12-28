//! Chain of Responsibility for pre-trade risk checks.

type RiskCheckFn = Box<dyn Fn(f64) -> Result<(), String> + Send + Sync>;

/// Ordered list of checks evaluated in sequence until one rejects.
#[derive(Default)]
pub struct RiskChain {
    checks: Vec<(String, RiskCheckFn)>,
}

impl RiskChain {
    /// Empty chain (approves by default).
    pub fn new() -> Self {
        Self::default()
    }

    /// Append a named check.
    pub fn add<F>(mut self, name: impl Into<String>, check: F) -> Self
    where
        F: Fn(f64) -> Result<(), String> + Send + Sync + 'static,
    {
        self.checks.push((name.into(), Box::new(check)));
        self
    }

    /// Run all checks in order; returns `Ok(())` if all approve.
    pub fn approve(&self, notional: f64) -> Result<(), String> {
        for (name, check) in &self.checks {
            check(notional).map_err(|e| format!("{name}: {e}"))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chain_approves_valid_order() {
        let chain = RiskChain::new()
            .add("positive", |n| {
                if n > 0.0 {
                    Ok(())
                } else {
                    Err("must be positive".into())
                }
            })
            .add("limit", |n| {
                if n <= 10_000.0 {
                    Ok(())
                } else {
                    Err("over limit".into())
                }
            });
        assert!(chain.approve(5_000.0).is_ok());
    }

    #[test]
    fn max_notional_rejects_large_order() {
        let chain = RiskChain::new().add("limit", |n| {
            if n <= 10_000.0 {
                Ok(())
            } else {
                Err("over limit".into())
            }
        });
        assert!(chain.approve(50_000.0).is_err());
    }
}
