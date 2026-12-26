# heyu Design

`heyu` is a native macOS voice assistant daemon with a menu bar presence and an embedded web UI. It uses the local `agy` CLI (backed by the user's Antigravity subscription) in full-agent mode as its primary brain, with clean boundaries for local Apple Silicon voice I/O, pluggable history storage, and future Realtime voice APIs.

All domain terms are defined in [`GLOSSARY.md`](./GLOSSARY.md). Key architectural choices are recorded in [`docs/adr/`](./docs/adr/README.md).

## Table of Contents

1. [Architecture & Crate Boundaries](#1-architecture--crate-boundaries)
2. [Activation & Local Voice Pipeline](#2-activation--local-voice-pipeline)
3. [Barge-In & Cancellation Policy](#3-barge-in--cancellation-policy)
4. [Brain Backends & Full-Agent Mode](#4-brain-backends--full-agent-mode)
5. [Sessions & History Storage](#5-sessions--history-storage)
6. [Menu Bar & Embedded Web UI](#6-menu-bar--embedded-web-ui)
7. [Security & Loopback-Only Boundary](#7-security--loopback-only-boundary)
8. [Configuration & Quality Gate](#8-configuration--quality-gate)

## 1. Architecture & Crate Boundaries

```
heyu-daemon (CLI + daemon lifecycle + macOS menu bar + global hotkey)
 ├── heyu-web   (loopback-only Axum HTTP API + zero-Node embedded web UI)
 ├── heyu-brain (AgyBrain NDJSON/CLI adapter; future RealtimeBrain adapters)
 ├── heyu-audio (CoreAudio VoiceProcessingIO capture, Wake word, VAD, STT, TTS)
 ├── heyu-store (HistoryStore trait: SQLite default, optional Postgres & ClickHouse)
 └── heyu-core  (Config, Assistant state machine, Session/Turn models, trait boundaries)
```

- **`heyu-core`** has zero OS, audio, or network side effects. Every state transition, config invariant, and session timeout rule is tested deterministically without external processes.
- **`heyu-brain`** and **`heyu-audio`** isolate external subprocesses and macOS CoreAudio/Speech APIs behind `heyu-core` traits.
- **`heyu-web`** owns the local HTTP API and compiles static HTML/CSS/JS assets directly into the binary.
- **`heyu-daemon`** wires all crates into a single `heyu` binary (`run`, `ask`, `status`) and owns the macOS `NSStatusItem` menu bar and global hotkey loop.

## 2. Activation & Local Voice Pipeline

`heyu` supports **dual activation** on macOS:
1. **Global Hotkey:** Immediate transition from `Idle` → `Listening` (or **Barge-in** when `Speaking`).
2. **Always-On Wake Word:** Local 16 kHz keyword detector running continuously on the microphone stream while unmuted.

### End-to-End Voice Flow

1. **Mic capture + AEC:** CoreAudio `VoiceProcessingIO` captures 16 kHz mono `s16le` PCM frames in RAM with hardware-accelerated acoustic echo cancellation and noise suppression.
2. **Utterance framing:** Once activated, audio buffers in RAM until **VAD** (Silero VAD) detects end-of-speech silence.
3. **Local STT:** The buffered utterance is transcribed locally on Apple Silicon (`whisper.cpp` / Apple Speech) into a **Prompt**.
4. **Streaming Brain Turn:** The prompt is sent to **Agy brain** (`agy -p --input-format stream-json --output-format stream-json --conversation <id>`).
5. **Streaming TTS:** Completed sentences from the reply stream are queued to **Speaker** (macOS `AVSpeechSynthesizer` / `say`) so playback begins before the full turn finishes.
6. **Audio Privacy:** Raw microphone audio stays strictly in RAM and is discarded after transcription; nothing is written to disk.

## 3. Barge-In & Cancellation Policy

While the assistant is `Speaking`, three **Barge-in** signals are active:
- **Hotkey** (explicit)
- **Wake-word barge-in** (wake word detected on the AEC-cleaned mic stream)
- **Speech-onset barge-in** (sustained human speech detected by VAD on the AEC-cleaned mic stream)

### Safe Cancellation Split
Because `heyu` runs `agy` in **full-agent mode** (where `agy` may be editing files or running shell commands), interruption is intentionally split into two tiers:
- **Barge-in (default on voice/hotkey interrupt):** Immediately stops **TTS** playback and clears queued speech, then transitions to `Listening` for the next user utterance. Any in-flight `agy` tool calls are allowed to settle cleanly so files and commands are not left half-applied.
- **Explicit cancel:** Triggered via a dedicated cancel action (menu bar "Cancel Turn", Web UI cancel button, or cancel hotkey). Terminates the in-flight `agy` process and stops all TTS playback.

## 4. Brain Backends & Full-Agent Mode

- **Primary (`AgyBrain`):** Spawns the local `agy` CLI using the user's existing Antigravity subscription in full-agent mode (auto-approving tool calls so `heyu` acts as a hands-free coding/ops assistant). No separate API keys are required.
- **Future (`RealtimeBrain`):** Gemini Live and OpenAI Realtime voice backends plug into the same `Brain` / voice-session boundary when API keys are configured, bypassing local STT/TTS for native audio-to-audio turns.

## 5. Sessions & History Storage

- **Conversation continuity:** Each **Session** binds to an `agy` conversation ID (`--conversation <id>`). Follow-up turns within the **Idle timeout** (default 10 minutes) resume the same conversation; after the timeout (or on manual reset), `heyu` starts a fresh conversation.
- **Dual persistence:**
  - `agy` remains the source of truth for full agent transcripts, tool calls, and model context.
  - `heyu` mirrors **Session** and **Turn** records into a pluggable **History store** (`HistoryStore` trait) for fast Web UI queries, analytics, and cross-backend history:
    - **SQLite** (default, zero-config local database under `~/.config/heyu/history.db`)
    - **PostgreSQL** (optional feature/config for centralized multi-machine history)
    - **ClickHouse** (optional feature/config for high-volume telemetry/history analytics)

## 6. Menu Bar & Embedded Web UI

- **Native Menu Bar (`heyu-daemon`):** Always-visible macOS status item reflecting live **State** (`Idle`, `Listening`, `Thinking`, `Speaking`, `Muted`), with quick actions: Toggle Listening, Mute Mic, Cancel Turn, New Session, Open Web UI, Quit.
- **Embedded Web UI (`heyu-web`):** Lightweight HTML/CSS/JS compiled directly into the Rust binary (zero Node/npm toolchain). Displays live state, session history, interactive prompt box, mute/speech toggles, and cancel controls.

## 7. Security & Loopback-Only Boundary

Because `heyu` delegates to `agy` in full-agent mode, network exposure is strictly restricted:
- `heyu-web` **only permits loopback bind addresses** (`127.0.0.1` or `::1`). Attempting to configure `0.0.0.0` or any non-loopback IP is rejected at config validation and at server startup.
- No remote LAN access is exposed by the daemon.

## 8. Configuration & Quality Gate

- **Config location:** `~/.config/heyu/config.toml` (overridable via `--config`).
- **Engineering gate (`just gate`):** Matches `wrq`'s strict Rust discipline:
  - `clippy::pedantic`, no-panic lints, `unsafe_code = "deny"`, `missing_docs = "deny"`, `unused = "deny"`, `RUSTFLAGS="-D warnings"`
  - `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --document-private-items`
  - `cargo nextest` with 5 s soft / 10 s hard limits (`--profile limits`)
  - `cargo-crap` ≤ 30 and ≥ 90% per-function line coverage across all hand-written production code
