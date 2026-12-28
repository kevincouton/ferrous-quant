//! Pipeline pattern: composable processors over stream elements.

/// A single transformation stage.
pub trait Processor<T>: Send {
    /// Process one element.
    fn process(&self, input: T) -> T;
}

impl<T, F> Processor<T> for F
where
    F: Fn(T) -> T + Send,
{
    fn process(&self, input: T) -> T {
        self(input)
    }
}

/// Chain of same-type processors.
pub struct Pipeline<T> {
    stages: Vec<Box<dyn Processor<T>>>,
}

impl<T> Pipeline<T> {
    /// Empty pipeline (identity).
    pub fn new() -> Self {
        Self { stages: Vec::new() }
    }

    /// Append a processing stage.
    pub fn push<P: Processor<T> + 'static>(mut self, stage: P) -> Self {
        self.stages.push(Box::new(stage));
        self
    }

    /// Run input through all stages in order.
    pub fn run(&self, mut input: T) -> T {
        for stage in &self.stages {
            input = stage.process(input);
        }
        input
    }
}

impl<T> Default for Pipeline<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pipeline_chains_processors() {
        let p = Pipeline::new()
            .push(|x: f64| x.max(0.0))
            .push(|x: f64| x * 2.0);
        assert!((p.run(-5.0) - 0.0).abs() < 1e-12);
        assert!((p.run(4.0) - 8.0).abs() < 1e-12);
    }
}
