# ADR 0003: Barge-in triggers, safe tool cancellation, and RAM-only audio

- **Status:** Accepted
- **Date:** 2026-12-26

## Context

Natural voice assistants must allow the user to interrupt (`Barge-in`) while speaking. However, because `heyu` runs `agy` in full-agent mode, abruptly killing an in-flight `agy` process on every accidental barge-in (e.g., background speech triggering VAD) could interrupt a file edit or shell command mid-execution.

Separately, continuous always-on microphone capture raises privacy concerns if raw audio is written to disk.

## Decision

1. Enable three **Barge-in** triggers during `Speaking`:
   - Global **Hotkey**
   - **Wake-word barge-in** on the AEC-cleaned mic stream
   - **Speech-onset barge-in** via Silero VAD on the AEC-cleaned mic stream
2. Split interruption into two distinct operations:
   - **Barge-in** immediately stops **TTS** playback and transitions to `Listening`, while letting any in-flight `agy` tool calls finish cleanly in the background.
   - **Explicit cancel** (dedicated cancel hotkey, menu bar "Cancel Turn", or Web UI cancel button) terminates the in-flight `agy` process in addition to stopping TTS.
3. Keep all microphone audio strictly in RAM; never persist raw audio recordings to disk by default.

## Consequences

- Hands-free interruption feels immediate and responsive.
- Accidental VAD triggers cannot corrupt workspace files or abort running commands.
- Users retain a clear escape hatch (`Explicit cancel`) when they genuinely want to abort an agent action.
- Zero on-disk audio footprint by default.
