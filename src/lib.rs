//! Axiom & Determinacy Compass.
//!
//! `data`, `scoring` and `state` are plain Rust and run under `cargo test`;
//! `storage`, `compass` and `app` touch the browser.

pub mod app;
pub mod compass;
pub mod data;
pub mod labels;
pub mod scoring;
pub mod state;
pub mod storage;
