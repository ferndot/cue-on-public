# ADR-0006: Cargo workspace and hexagonal crate layout

## Status

Accepted

- Date: 2026-10-29

## Context

ADR-0002 requires a pure domain with adapters at the edges. Crate boundaries are the cheapest way to make that compile-time enforced.

## Decision

The project is one Cargo workspace with these members:

- `crates/cue-on-domain`: aggregates, events and the strategy evaluator. No I/O dependencies.
- `crates/cue-on-app`: commands, queries and port traits.
- One crate per adapter, named `cue-on-<name>`, for example `cue-on-store-sqlite`, `cue-on-analysis-*`, `cue-on-rekordbox-xml`, `cue-on-traktor`, `cue-on-serato`, `cue-on-engine` and `cue-on-fs`.
- Driving applications: `apps/cue-on-cli` and `apps/cue-on-desktop` (Tauri).

Bounded contexts (library, analysis, cueing, strategy, integration) are modules inside the domain and app crates until their size requires a split.

## Alternatives considered

- One crate per bounded context from the start: more boilerplate, premature.
- One crate with modules: layering is only by convention.

## Consequences

- Cargo rejects a cyclic dependency between an adapter and the domain, but it does not stop the domain or app from pulling in a third-party I/O crate. The architecture check in the Enforcement section closes that gap.
- Adapter crate names must carry the `cue-on-` prefix, because the check derives each crate's layer from its name.

## Enforcement

- Adapter crates may depend on the app and domain crates, never the reverse.
- The domain depends on no workspace crate. The app depends only on the domain.
- Neither the domain nor the app may reach a listed I/O crate, directly or transitively.
- The UI crate may not depend on driven adapters.
- These rules are checked by the `arch-check` test, which runs under `cargo test`. `cargo-deny` enforces the dependency policy (ADR-0011) and advisories.
