# ADR-0001: Use Rust

## Status

Accepted

- Date: 2026-10-29

## Context

CueOn must scan and analyze very large audio libraries quickly and ship as a desktop app.

## Decision

The core and adapters are implemented in Rust, on the stable toolchain, in a Cargo workspace.

## Alternatives considered

- Python or TypeScript: simpler parsers exist for some DJ formats, but analysis is slower and packaging is heavier.

## Consequences

- Some audio-analysis ecosystem gaps need bindings or custom code.

## Enforcement

- Core logic is Rust. Non-Rust code is limited to the UI frontend (ADR-0005).
