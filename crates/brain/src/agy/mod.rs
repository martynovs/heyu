//! `agy` CLI brain adapter.
//!
//! Re-exports [`AgyBrain`] for non-interactive prompt execution via `agy -p`.

mod cli;

pub use cli::AgyBrain;

#[cfg(test)]
mod tests;
