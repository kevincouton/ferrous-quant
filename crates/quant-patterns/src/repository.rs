//! Repository pattern: queryable in-memory data access abstraction.

use std::collections::HashMap;

/// In-memory repository keyed by an identifier.
#[derive(Debug, Default)]
pub struct InMemoryRepository<K, V> {
    items: HashMap<K, Vec<V>>,
}

impl<K: Eq + std::hash::Hash, V> InMemoryRepository<K, V> {
    /// Empty repository.
    pub fn new() -> Self {
        Self {
            items: HashMap::new(),
        }
    }

    /// Insert a value under `key`.
    pub fn insert(&mut self, key: K, value: V) {
        self.items.entry(key).or_default().push(value);
    }

    /// Fetch all values matching a predicate under `key`.
    pub fn fetch<F>(&self, key: &K, predicate: F) -> Vec<&V>
    where
        F: Fn(&V) -> bool,
    {
        self.items
            .get(key)
            .map(|v| v.iter().filter(|item| predicate(item)).collect())
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repository_fetch_returns_matching_points() {
        let mut repo = InMemoryRepository::new();
        repo.insert("AAPL", (1, 150.0_f64));
        repo.insert("AAPL", (2, 155.0_f64));
        repo.insert("AAPL", (3, 160.0_f64));
        let high = repo.fetch(&"AAPL", |p| p.1 >= 155.0);
        assert_eq!(high.len(), 2);
        assert!(repo.fetch(&"MSFT", |_| true).is_empty());
    }
}
