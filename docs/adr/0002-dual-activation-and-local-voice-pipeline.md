# ADR 0002: Dual activation (hotkey + wake word) and local Apple Silicon voice pipeline

- **Status:** Accepted
- **Date:** 2026-12-26

## Context

On macOS, users interact with a desktop assistant in two modes: hands-free across the room (speaker-style) and silently at the keyboard. Relying solely on a hotkey breaks hands-free use; relying solely on a wake word is awkward in meetings or quiet offices.

Additionally, because `AgyBrain` is text/NDJSON-based, `heyu` needs fast, reliable speech-to-text (STT) and text-to-speech (TTS) without requiring cloud speech APIs or proprietary smart-speaker vendor libraries.

## Decision

1. Support **both** a global macOS **Hotkey** and an always-on local **Wake word** (OpenWakeWord / KWS) as **Activation** mechanisms, plus a one-click microphone mute toggle in the menu bar and Web UI.
2. Capture 16 kHz mono PCM through macOS CoreAudio (`VoiceProcessingIO`) to get hardware-accelerated acoustic echo cancellation (AEC) and noise suppression natively.
3. Run **VAD** (Silero VAD) and **STT** locally on Apple Silicon (`whisper.cpp` / Apple Speech), and play replies via macOS native **TTS** (`AVSpeechSynthesizer` / `say`) with sentence-level streaming.

## Consequences

- Works completely offline for activation, AEC, VAD, STT, and TTS; only the `agy` turn uses the network.
- No dependency on proprietary Linux/smart-speaker libraries (`libyandex_vqe.so`, `libyandex_spotter.so`, ALSA).
- Requires macOS Microphone permission (and Accessibility permission for global hotkeys if packaged).
