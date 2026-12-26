//! Axum router and embedded web UI handlers for `heyu`.
//!
//! Re-exports [`router`] and [`serve`] for embedding inside the daemon.

mod routes;

pub use routes::{router, serve, AskRequest, AskResponse};

#[cfg(test)]
mod tests;
