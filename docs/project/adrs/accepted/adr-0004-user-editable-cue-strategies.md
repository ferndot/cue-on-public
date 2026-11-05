# ADR-0004: Cue strategies are user-editable data

## Status

Accepted

- Date: 2026-10-29

## Context

Users must be able to create and edit cue strategies easily. Common strategies ship with the product.

## Decision

A cue strategy is versioned data: rules over anchors, bars, beats and offsets. It is not hard-coded logic. Built-in strategies ship as data in the same format. A strategy consumes analysis anchors and the beat grid, and emits marker intents of a given kind (hot cue, memory cue, loop with length, and later kinds). Applying a strategy records events that include the strategy version.

### Where a strategy applies

The library has one default strategy, chosen by the user. Any track can be re-cued individually with a different strategy. The strategy used (id and version) is recorded per track in the applying event. The strategy for a run is resolved in this order: an explicit choice, then the track's last strategy, then the library default.

## Alternatives considered

- Hard-coded strategies in Rust: faster to build, but not user-editable.
- Per-playlist strategies: more flexible, but adds UI and rules for resolving a track that sits in several playlists. Not adopted.

## Consequences

- Needs a strategy schema, a validator, a preview and an editor UI.
- The library default is a setting. Re-cueing a single track needs the last-used strategy stored per track.

## Enforcement

- Built-in strategies must not use code paths that are unavailable to user-defined strategies.
- The strategy evaluator is generic over marker kind.
