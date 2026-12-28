//! Typestate pattern: order validity transitions enforced at compile time.

use std::marker::PhantomData;

/// Initial unvalidated state.
pub struct New;
/// Validated, ready to execute state.
pub struct Validated;
/// Executed state (no further transitions).
pub struct Executed;

/// Order whose type parameter encodes its lifecycle state.
#[derive(Debug)]
pub struct TypedOrder<S> {
    /// Symbol.
    pub symbol: String,
    _state: PhantomData<S>,
}

impl TypedOrder<New> {
    /// Create a new order in the `New` state.
    pub fn new(symbol: impl Into<String>) -> Self {
        Self {
            symbol: symbol.into(),
            _state: PhantomData,
        }
    }

    /// Validate into the `Validated` state.
    pub fn validate(self) -> Result<TypedOrder<Validated>, String> {
        if self.symbol.is_empty() {
            return Err("empty symbol".into());
        }
        Ok(TypedOrder {
            symbol: self.symbol,
            _state: PhantomData,
        })
    }
}

impl TypedOrder<Validated> {
    /// Execute into the terminal `Executed` state.
    pub fn execute(self) -> TypedOrder<Executed> {
        TypedOrder {
            symbol: self.symbol,
            _state: PhantomData,
        }
    }
}

impl TypedOrder<Executed> {
    /// Symbol of the executed order.
    pub fn symbol(&self) -> &str {
        &self.symbol
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typestate_compile_time_safety() {
        let executed = TypedOrder::new("AAPL")
            .validate()
            .expect("valid symbol")
            .execute();
        assert_eq!(executed.symbol(), "AAPL");
        // `TypedOrder::new("").execute()` does not compile: `execute` is only on Validated.
    }
}
