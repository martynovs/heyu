//! CLI and daemon orchestration for the `heyu` macOS assistant.
//!
//! Exposes command parsing and runtime wiring so both `main.rs` and integration
//! tests share the exact same entry points.

pub mod cli;
