# ADR 0006: Zero-Node embedded Web UI and native macOS menu bar item

- **Status:** Accepted
- **Date:** 2026-12-26

## Context

`heyu` needs two user-facing surfaces on macOS: an always-available menu bar presence for glanceable state and quick controls, and a browser dashboard for viewing conversation history, typing prompts, and managing settings. Maintaining a separate Node/npm/React build pipeline adds toolchain friction and CI overhead to a pure-Rust project.

## Decision

1. Embed a lightweight HTML/CSS/JS **Embedded web UI** directly into `heyu-web` at compile time (`include_str!` / `include_bytes!`) with zero Node/npm build dependency.
2. Host a native macOS **Menu bar item** (`NSStatusItem`) inside `heyu-daemon` showing live **State** (`Idle`, `Listening`, `Thinking`, `Speaking`, `Muted`) and quick actions (Listen, Mute, Cancel Turn, New Session, Open Web UI, Quit).

## Consequences

- Single self-contained Rust binary with fast builds and a pure-Rust `just gate`.
- Instant menu bar feedback without keeping a browser tab open.
- If the Web UI outgrows vanilla HTML/CSS/JS later, it can be swapped behind `heyu-web` without affecting the API contract or other crates.
