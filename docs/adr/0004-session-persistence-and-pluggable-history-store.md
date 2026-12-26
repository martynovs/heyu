# ADR 0004: Persistent `agy` sessions with idle timeout and pluggable `HistoryStore`

- **Status:** Accepted
- **Date:** 2026-12-26

## Context

Users expect follow-up voice questions within a conversation to share context, while returning hours later should start a clean thread instead of dragging stale context forever. Additionally, configuration should live in standard Unix dotfiles (`~/.config/heyu`), and history should be queryable from the Web UI and optionally stored in external databases (PostgreSQL or ClickHouse) for multi-machine history or analytics.

## Decision

1. Store configuration in `~/.config/heyu/config.toml` (overridable via `--config`).
2. Bind each `heyu` **Session** to an `agy` **Conversation** ID (`agy --conversation <id>`). Automatically roll over to a new conversation after a configurable **Idle timeout** (default 10 minutes) or explicit "New Session" action.
3. Mirror **Session** and **Turn** metadata into a `HistoryStore` trait boundary:
   - **SQLite** as the default zero-config backend (`~/.config/heyu/history.db`).
   - **PostgreSQL** and **ClickHouse** as optional compile-time/config adapters behind the same `HistoryStore` trait.

## Consequences

- `agy` remains the authoritative store for model context and tool-call details, while `heyu`'s `HistoryStore` gives fast, backend-independent queries for the Web UI and cross-backend history (including future `RealtimeBrain` turns).
- Swapping storage from SQLite to PostgreSQL or ClickHouse requires no changes to `heyu-core`, `heyu-web`, or `heyu-daemon`.
