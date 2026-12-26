# Working in this repo

`heyu` is a native macOS voice assistant daemon with a menu bar presence and embedded web UI, built in Rust.
**Read first:** [`DESIGN.md`](./DESIGN.md) is the architecture, [`GLOSSARY.md`](./GLOSSARY.md) is the vocabulary, and [`docs/adr/`](./docs/adr/README.md) records architectural decisions.

## 1. Engineering discipline

- **Think before coding:** state assumptions explicitly, surface tradeoffs, ask when unclear.
- **Simplicity first:** minimum code that solves the problem, nothing speculative.
- **Surgical changes:** touch only what you must, match existing style.
- **Goal-driven execution:** verify every change against the quality gate.
- **Use the project's words:** follow [`GLOSSARY.md`](./GLOSSARY.md) in code, comments, docs, and commits. Avoid banned `_Avoid_` synonyms. Introduce new concepts in `GLOSSARY.md` in the same change.

## 2. Workflow & gate

- **Order after non-trivial changes:** `just clippy` → `just gate` → `just fmt` (`cargo fmt --all` last).
- **Lints & gate:**
  - Workspace enforces `clippy::pedantic`, `unused = "deny"`, `unsafe_code = "deny"`, `missing_docs = "deny"`, and `RUSTFLAGS="-D warnings"`.
  - Hand-written Rust must pass CRAP (≤ 30), **≥ 90% per-function line coverage**, and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --document-private-items`.
  - Tests have a **5 s soft / 10 s hard** limit (`--profile limits`). Gate tests never touch real audio hardware or live AI backends; real-hardware/live tests live in `e2e` modules (`just e2e`).

## 3. Module structure

- **`lib.rs` and every `mod.rs` are import-only** (module declarations and re-exports; `main.rs` is the exception).
- **Organize by domain:** keep production code in domain subdirectories under `src/` (avoid flat `src/` directories).
- **Concise module docs:** every production `.rs` file starts with a 2–4 line `//!` doc stating what it owns and how it works.
- **All tests live in `tests/`:** integration tests in `crates/<crate>/tests/`, `#[cfg(test)]` unit tests in `*/tests/` subdirectories (never flat beside production `.rs` files).

## 4. Crates

- `heyu-core` — Pure config, assistant state machine, and brain/audio trait boundaries (no OS/network I/O).
- `heyu-brain` — AI backend adapters (`agy` CLI using Antigravity subscription, plus future Realtime/local adapters).
- `heyu-audio` — macOS audio capture/playback and TTS (`say` / CoreAudio) boundaries.
- `heyu-web` — Local Axum HTTP API and embedded web UI.
- `heyu-daemon` — The `heyu` binary: CLI, daemon lifecycle, and macOS menu bar tray integration.

## 5. Conventions

- Scratch files and `tee` logs live in `./tmp/` (git-ignored).
- Task runner is `just` (`just --list`).
- **Commit or push only when asked.**
