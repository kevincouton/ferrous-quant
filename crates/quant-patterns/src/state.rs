//! State pattern: order lifecycle state transitions.

/// Lifecycle state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lifecycle {
    /// New.
    New,
    /// Open / working.
    Open,
    /// Closed.
    Closed,
}

/// State machine for a simple order lifecycle.
#[derive(Debug)]
pub struct OrderStateMachine {
    state: Lifecycle,
}

impl OrderStateMachine {
    /// Start in `New`.
    pub fn new() -> Self {
        Self {
            state: Lifecycle::New,
        }
    }

    /// Current state.
    pub fn state(&self) -> Lifecycle {
        self.state
    }

    /// Submit a new order (New -> Open).
    pub fn submit(&mut self) -> bool {
        self.try_set(Lifecycle::Open)
    }

    /// Close an open order (Open -> Closed).
    pub fn close(&mut self) -> bool {
        self.try_set(Lifecycle::Closed)
    }

    fn try_set(&mut self, next: Lifecycle) -> bool {
        match (self.state, next) {
            (Lifecycle::New, Lifecycle::Open) | (Lifecycle::Open, Lifecycle::Closed) => {
                self.state = next;
                true
            }
            _ => false,
        }
    }
}

impl Default for OrderStateMachine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lifecycle_transitions() {
        let mut m = OrderStateMachine::new();
        assert!(!m.close());
        assert!(m.submit());
        assert!(m.close());
        assert!(!m.submit());
    }
}
