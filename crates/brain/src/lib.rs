//! AI brain backends for `heyu`.
//!
//! Starts with `AgyBrain`, which delegates prompts to the local `agy` CLI using
//! the user's Antigravity subscription without requiring separate API keys.

pub mod agy;
