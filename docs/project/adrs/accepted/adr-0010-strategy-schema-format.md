# ADR-0010: Cue strategy schema format

## Status

Accepted

- Date: 2026-10-29

## Context

ADR-0004 makes strategies versioned, user-editable data. They need a file format and a schema. The format must be hand-editable with comments, report errors with the field and line, share one schema across the CLI, the UI editor and the built-in strategies, and use a maintained Rust toolchain.

## Decision

Strategies are TOML files.

- Top level: `schema_version` (format version, currently 1); `id` (`builtin.*` or `user.*`); `version` (content version, an integer recorded on every emitted marker); `name`; optional `description`; and an ordered list of `[[rule]]` entries.
- Rule fields: `id`; `anchor`; `occurrence` (an integer, `"last"` or `"all"`); `offset_bars` or `offset_beats` (signed integers); optional `repeat = { every_bars, until, max }`; `kind` (`hot_cue`, `memory_cue`, `loop`; later `fade_in`, `fade_out`, `load_point`, aligned with ADR-0008); `length_bars` or `length_beats` (required for and valid only with `loop`); `slot` (0 to 15, or `"auto"`, not for memory cues); `color` (a logical role or `#RRGGBB`); a `label` template; an AND-only `when` filter; and an `on_missing` fallback.
- Anchors form a closed enum: `track_start`, `first_downbeat`, `last_downbeat`, `track_end`, `intro_start`, `intro_end`, `outro_start`, `outro_end`, `drop`, `breakdown`, `phrase_start`. Additions are backward compatible.
- When rules conflict, the earlier rule wins.
- Unknown fields are errors. Validation uses serde types with `deny_unknown_fields`, plus a semantic pass that reports the field path and line. A JSON Schema is generated from the same types for the UI editor.
- Built-in strategies are embedded and loaded through the same parser and validator as user files.

## Alternatives considered

- YAML: type ambiguity, and the main Rust YAML crate is archived.
- JSON: no comments, and noisy to hand-edit. Kept as the interchange format for the generated schema.
- RON: Rust-specific syntax unfamiliar to DJs, with no editor ecosystem.
- A small DSL: parser and editor cost for little gain, and it invites the expressions that ADR-0004 excludes.
- Embedded scripting languages: rejected by ADR-0004.

## Consequences

- Strategies are plain files with comments. Diffs are readable, and strategies can be versioned.
- The anchor and colour vocabularies are a public contract between the analysis port (ADR-0009), strategies and adapters (ADR-0003).
- Offsets are integers in version 1.

## Enforcement

- Built-in strategies are loaded through the same parser and validator as user files. There is no hard-coded strategy logic.
- The evaluator is generic over marker kind.
- CI validates every shipped `builtin.*` file.
