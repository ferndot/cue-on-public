# ADR-0016: Folder watching with notify

## Status

Accepted

- Date: 2026-10-31

## Context

Source folders (ADR-0015) should reflect audio files that are added, changed or removed on disk, without a manual refresh.

## Decision

- Use `notify` 8 in the `cue-on-fs` adapter only, as `watch_folder`, which calls back when an audio file is created, modified or removed. The crate is licensed CC0-1.0 OR Artistic-2.0, and its dependencies are MIT or Apache-2.0. Both are allowed under ADR-0011.
- `cue-on-desktop` runs one watcher per source folder and emits a `folder-changed` Tauri event. The frontend re-reads that folder after a 500 ms quiet period.

## Alternatives considered

- Polling on a timer: no dependency, but wasteful on large libraries and slow to react.
- `notify-debouncer-full`: moves debouncing into Rust, adding a crate for what a frontend timer already does.

## Consequences

- Watching is recursive and OS-backed (ReadDirectoryChanges, FSEvents, inotify).
- A re-read only adds tracks. Removing a file from disk does not remove its track; see ADR-0017 for hiding and deletion.
- Network drives and some cloud-synced folders may not deliver events. Startup and adding a folder still re-read it.
- Behaviour on macOS, on Linux and in very large folders is not yet verified.

## Enforcement

- `arch-check` fails if the domain or app reach `notify`.
- `cargo deny` bans it outside `cue-on-fs`.
