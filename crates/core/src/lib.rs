//! Core domain types, configuration, and trait boundaries for `heyu`.
//!
//! Keeps state transitions, config parsing, and assistant contracts free of OS
//! and network I/O so every rule is fast and deterministic under tests.

pub mod assistant;
pub mod config;
pub mod ports;
