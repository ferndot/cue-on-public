# ADR-0013: Audio tag reading with lofty

## Status

Accepted

- Date: 2026-10-30

## Context

Scanning a folder must read title, artist and duration from MP3, FLAC, WAV, AIFF, M4A and Ogg files. `lofty` is the broadest Rust option for reading and writing ID3, Vorbis comment and MP4 tags.

## Decision

Use `lofty` (MIT OR Apache-2.0) in the `cue-on-fs` adapter only, behind the `FolderScanner` port. The domain and application crates never depend on it. Files that `lofty` cannot parse are reported as skipped, not as errors.

## Alternatives considered

- `id3`, `metaflac`, `mp4ameta`: one crate per format. Narrower, but more glue code.
- Shelling out to ffprobe: adds an external runtime dependency and a licence surface.

## Consequences

- One dependency covers every format in the MVP and later tag writing (ADR-0012).
- The `lofty` version is pinned by `Cargo.lock`. A major version bump is an adapter-only change.
- Behaviour on malformed or very large files is not yet tested.

## Enforcement

- `arch-check` fails if the domain or app crates reach `lofty`.
- `cargo deny` bans it outside `cue-on-fs`.
