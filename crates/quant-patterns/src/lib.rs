//! Reusable Gang-of-Four design patterns applied to trading systems.
//!
//! `actor`, `builder`, `command`, `observer`, and `strategy` are the committed
//! original modules. The remaining modules (`chain`, `pipeline`, `state`,
//! `typestate`, `repository`, `visitor`) were reconstructed from the catalog in
//! `docs/DESIGN_PATTERNS.md` and `docs/TEST_REPORT.md` because their source files
//! were never committed to git.

pub mod actor;
pub mod builder;
pub mod chain;
pub mod command;
pub mod observer;
pub mod pipeline;
pub mod repository;
pub mod state;
pub mod strategy;
pub mod typestate;
pub mod visitor;
