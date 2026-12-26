# ADR 0001: Use local `agy` CLI in full-agent mode as default Brain

- **Status:** Accepted
- **Date:** 2026-12-26

## Context

`heyu` needs an AI backend on macOS without requiring the user to purchase or manage separate cloud API keys up front. The user already has an Antigravity (`agy`) subscription and the `agy` CLI installed locally, which supports non-interactive execution (`agy -p`), persistent conversations (`--conversation`), and bidirectional NDJSON streaming (`--input-format stream-json --output-format stream-json`).

At the same time, native Realtime voice APIs (Gemini Live, OpenAI Realtime) may be desired later for ultra-low-latency audio-to-audio conversations.

## Decision

1. Make `AgyBrain` (wrapping the local `agy` CLI) the default `Brain` implementation.
2. Run `AgyBrain` in **full-agent mode** (auto-approving tool calls) so `heyu` operates as a hands-free voice-driven coding and operations assistant.
3. Keep `Brain` behind a clean trait boundary in `heyu-core` so `RealtimeBrain` adapters (Gemini Live, OpenAI Realtime) can be added later without changing the assistant state machine, Web UI, or menu bar.

## Consequences

- Zero extra API keys or billing setup required to run `heyu`.
- Full access to `agy`'s existing MCP servers, tools, skills, and workspace capabilities.
- Because `agy` runs with auto-approved tools, strict security boundaries are mandatory elsewhere (see [ADR 0003](./0003-barge-in-triggers-and-safe-cancellation.md) and [ADR 0005](./0005-loopback-only-http-api.md)).
- Voice latency depends on local STT + streaming `agy` + streaming TTS until a `RealtimeBrain` is optionally configured.
