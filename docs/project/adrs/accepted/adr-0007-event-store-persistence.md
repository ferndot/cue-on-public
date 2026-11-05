# ADR-0007: Event store and persistence

## Status

Accepted

- Date: 2026-10-29

## Context

ADR-0002 requires event sourcing for the write model. The Rust event-sourcing crates evaluated were a poor fit for a single local database file, so the store is implemented in-house on SQLite.

## Decision

The event store is an append-only store on SQLite, accessed through rusqlite with the `bundled` feature, WAL journaling and `synchronous=FULL`. It has a synchronous API behind an `EventStore` port, and a single writer thread.

- Table `events(global_seq, stream_id, version, type, schema_ver, payload, meta, recorded_at)`, with UNIQUE(stream_id, version) for optimistic concurrency.
- Streams exist per track, per strategy, and one library stream. A whole-library action is a batch of per-track appends in one transaction, sharing a `batch_id`.
- Payloads are versioned JSON, immutable on disk. They are upcast on read by pure functions per (type, version), with golden-file tests.
- Projections for the UI read model are updated in the same transaction. Other projections are checkpointed and run asynchronously. Rebuilds replay events in `global_seq` order.
- Snapshots are an optional cache, off for short track streams.
- Undo appends compensating events. Strategy replay is a command that diffs and appends only the deltas.
- Events record the strategy id and version, the analyzer version, the batch id and the provenance (strategy or manual).
- There is one database file per user library.

## Alternatives considered

- cqrs-es with sqlite-es: maintained, but async-first, and it couples aggregates to its trait and schema.
- sqlx: async and pooling add nothing for a single local file.
- redb: a fast key-value store with no SQL for projections or inspection.
- CRUD over SQLite: rejected by ADR-0002.

## Consequences

- The project owns the store code, an upcasting registry and schema migration through `user_version`.
- Appends are batched per command. A commit per event is not acceptable. With batching, `synchronous=FULL` is affordable.
- Large analysis artifacts are referenced by hash rather than stored inline.
- Undo needs an inverse for each event type.

## Enforcement

- Only the store adapter touches SQL.
- Projections are rebuildable from events. A test rebuilds them and compares the result.
- Golden-file upcasting tests fail CI if an event type changes without a new `schema_ver`.
