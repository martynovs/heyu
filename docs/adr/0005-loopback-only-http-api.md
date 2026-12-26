# ADR 0005: Strictly loopback-only HTTP API boundary

- **Status:** Accepted
- **Date:** 2026-12-26

## Context

Because `heyu` runs `agy` in full-agent mode (auto-approved tools), anyone who can call `POST /api/ask` effectively has local code-execution capabilities on the Mac. Exposing the HTTP server on `0.0.0.0` or a LAN IP—even accidentally—would create a severe remote code execution risk.

## Decision

1. Enforce a **Loopback-only boundary** in both `Config::validate()` and `heyu-web` server startup: only loopback IP addresses (`127.0.0.1`, `::1`, or `localhost` resolving strictly to loopback) are permitted.
2. Refuse to start if any non-loopback bind address is configured.

## Consequences

- Eliminates LAN/network exposure by construction, without forcing authentication friction on local browser usage.
- If remote control is ever desired in the future, it must be layered through an explicitly authenticated tunnel (e.g., SSH port forwarding or `agy remote-control`), never by relaxing the daemon bind policy.
