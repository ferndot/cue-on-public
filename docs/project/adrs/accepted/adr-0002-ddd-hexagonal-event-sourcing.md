# ADR-0002: DDD, hexagonal architecture, event sourcing

## Status

Accepted

- Date: 2026-10-29

## Context

CueOn needs undo, an audit trail explaining why a cue exists, replay when a strategy changes, and integrations that can be swapped without touching the core.

## Decision

- Domain-driven design with a pure domain crate: aggregates, value objects and domain events, with no I/O.
- Hexagonal architecture: the domain and application layers define ports. The UI, persistence, audio analysis and DJ software integrations are adapters.
- Event sourcing for the write model: state changes are append-only domain events. Reads come from projections.
- SOLID principles apply. Dependencies point inward.

## Alternatives considered

- CRUD over SQLite: simpler, but loses history, undo and replay.

## Consequences

- More upfront structure.
- Projections and snapshots are needed for large libraries.

## Enforcement

- The domain crate must not depend on I/O, database, UI or DJ software crates.
- Adapter crates depend on domain and application crates. The domain and application crates never depend on adapter crates.
- State changes go through events, not direct mutation of persisted rows.
