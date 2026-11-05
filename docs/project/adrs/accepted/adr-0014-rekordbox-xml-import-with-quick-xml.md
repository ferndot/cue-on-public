# ADR-0014: Rekordbox XML import with quick-xml

## Status

Accepted

- Date: 2026-10-30

## Context

Users import tracks and markers from a Rekordbox XML export. ADR-0003 places DJ software support in adapters behind ports, and ADR-0008 fixes the canonical marker model. Streaming parsing with `quick-xml` is fast and keeps unknown attributes, which serde-derived structs would drop.

## Decision

- Add `quick-xml` (MIT) to the new adapter crate `cue-on-rekordbox-xml` only. `arch-check` bans it for the domain and app, and `deny.toml` restricts it to that crate.
- Define the `MarkerSource` port and the `import_markers` use case in `cue-on-app`. The adapter implements `MarkerSource` and returns canonical markers. The vendor text of each time is kept in `Position.raw_native`.
- Mapping: Type 0 with Num -1 is a memory cue. Type 0 with Num 0 or higher is a hot cue. Type 4 is a loop: Num -1 is a memory loop, and Num 0 or higher is a hot loop.
- Add the event type `MarkersImported` (schema_ver 1) alongside `TrackDiscovered`, in the track's stream (ADR-0007). The payload JSON is built in `cue-on-store-sqlite`.
- Parsing is streaming and read-only.

## Alternatives considered

- Serde-derived structs: lose unknown attributes.
- An order-preserving document tree: not needed until the export (write) path exists.

## Consequences

- Types 1, 2 and 3, and unknown type codes, are counted and skipped. They are not stored as `VendorSpecific` markers (ADR-0008) yet.
- Tracks are keyed by their decoded `Location`, or by `rekordbox-xml:<TrackID>` when there is none. A track already in the library is not merged on re-import.
- The adapter is tested against one fixture from a Rekordbox 7.2.19 export. Cross-version testing is not yet done.

## Enforcement

- `arch-check`: the domain and app must not reach `quick-xml`.
- `cargo deny`: the wrapper restriction.
- Golden and property test suites in `crates/cue-on-rekordbox-xml/tests`.
- Cucumber features in `apps/cue-on-cli/tests`.
