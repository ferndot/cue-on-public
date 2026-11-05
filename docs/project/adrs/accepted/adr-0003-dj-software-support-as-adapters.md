# ADR-0003: DJ software support lives in adapters

## Status

Accepted

- Date: 2026-10-29

## Context

Rekordbox, Serato, Traktor, Engine DJ and others each store cues, loops, beat grids and other markers differently, with different limits, units and colours.

## Decision

Each DJ application is an adapter that implements application-layer ports: a marker source port and a marker sink port. The canonical marker model (hot cues, memory cues, loops, grid markers and other kinds) is authoritative. Adapters map to and from it. Each adapter declares a per-kind capability table (read, write, lossy, none; slot limits). On export, anything dropped or approximated is reported in a per-kind, per-track loss report.

## Alternatives considered

- One vendor format (Rekordbox XML) as the internal model: couples the domain to one vendor.

## Consequences

- Round trips can be lossy. Losses are reported, not hidden.
- Each adapter needs golden-file tests built from real exports.

## Enforcement

- No vendor-specific types, paths, byte layouts or colour palettes in the domain or application crates.
- Each adapter publishes its capability table. A test asserts that its loss report matches the table for a fixture containing every kind.
