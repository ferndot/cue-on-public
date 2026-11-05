# ADR-0005: UI framework

## Status

Accepted

- Date: 2026-10-29

## Context

The UI must stay responsive with very large track tables and waveforms, on Windows and macOS, while business logic stays in Rust. Qt via cxx-qt was the runner-up among the candidates considered (Slint, egui, iced, Dioxus and GPUI were also evaluated).

## Decision

The UI is Tauri 2, acting as a driving adapter over the application layer. The frontend is Svelte with TypeScript, pinned to exact versions.

Design notes:

- Precompute and cache a multi-resolution peak pyramid in Rust.
- Use optimistic UI updates with asynchronous commit for marker drags.
- Sort and filter large tables in Rust, not on the UI thread.

## Alternatives considered

- Qt via cxx-qt: fallback only. It is adopted only if table performance or memory on macOS fails. Its licence must be checked against ADR-0011 first.

## Consequences

- Tauri 2 runs a Rust backend with a web frontend. The Rust side is the single place for business rules and performance-critical work.
- Cost: two languages and a WebView per platform.
- macOS WKWebView behaviour is not yet verified.

## Enforcement

- The UI calls application-layer commands and queries only. There are no business rules in the frontend.
