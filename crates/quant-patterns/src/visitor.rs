//! Visitor pattern: compute portfolio analytics without changing node types.

/// Visitor accumulating portfolio metrics.
pub trait Visitor {
    /// Visit a position leaf `(quantity, price)`.
    fn visit_position(&mut self, quantity: f64, price: f64);
    /// Visit cash.
    fn visit_cash(&mut self, amount: f64);
}

/// A portfolio component.
pub trait Component {
    /// Accept a visitor.
    fn accept(&self, visitor: &mut dyn Visitor);
}

/// Position leaf.
pub struct PositionNode {
    /// Quantity.
    pub quantity: f64,
    /// Mark price.
    pub price: f64,
}

impl Component for PositionNode {
    fn accept(&self, visitor: &mut dyn Visitor) {
        visitor.visit_position(self.quantity, self.price);
    }
}

/// Composite group of components.
pub struct GroupNode {
    /// Children.
    pub children: Vec<Box<dyn Component>>,
}

impl Component for GroupNode {
    fn accept(&self, visitor: &mut dyn Visitor) {
        for child in &self.children {
            child.accept(visitor);
        }
    }
}

/// Market value calculator.
#[derive(Debug, Default)]
pub struct MarketValueVisitor {
    /// Accumulated total value.
    pub total: f64,
}

impl Visitor for MarketValueVisitor {
    fn visit_position(&mut self, quantity: f64, price: f64) {
        self.total += quantity * price;
    }
    fn visit_cash(&mut self, amount: f64) {
        self.total += amount;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composite_visitor_visits_children() {
        let tree = GroupNode {
            children: vec![
                Box::new(PositionNode {
                    quantity: 2.0,
                    price: 100.0,
                }),
                Box::new(GroupNode {
                    children: vec![Box::new(PositionNode {
                        quantity: 1.0,
                        price: 50.0,
                    })],
                }),
            ],
        };
        let mut v = MarketValueVisitor::default();
        tree.accept(&mut v);
        assert!((v.total - 250.0).abs() < 1e-9);
    }
}
