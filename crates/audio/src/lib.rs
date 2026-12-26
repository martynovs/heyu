//! macOS audio output and speech synthesis adapters for `heyu`.
//!
//! Provides a native `say`-backed [`heyu_core::ports::Speaker`] and a silent
//! speaker for headless or muted runs.

pub mod speech;
