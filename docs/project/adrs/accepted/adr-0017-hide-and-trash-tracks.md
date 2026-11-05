# ADR-0017: Hiding tracks and moving their files to the system trash

## Status

Accepted

- Date: 2026-10-31

## Context

Users want to remove tracks from CueOn without touching their DJ software (hide), and to remove an audio file from disk from inside CueOn (delete). ADR-0012 covers writes to DJ software libraries. It names no rule for audio files.

## Decision

- **Hide.** `TrackHidden` and `TrackUnhidden` events are recorded in each track's stream (ADR-0007). A hidden track stays known but is left out of the library track list, so strategies and exports skip it. Playlists keep their entries, while exports and counts leave hidden tracks out. The library view has a "Show hidden" toggle that lists hidden tracks, flagged, with an Unhide action. Hiding needs no confirmation, and unhiding undoes it.
- **Delete.** The audio file is moved to the system trash (Recycle Bin, macOS Trash, or the freedesktop trash) through a `Trash` port in `cue-on-app`. It is implemented by `SystemTrash` in `cue-on-fs`, using the `trash` crate (MIT). Then `TrackDeleted` is recorded: CueOn forgets the track and its playlist entries. A file restored from the trash returns as a track through the folder watcher (ADR-0016).
- Only paths of known library tracks are accepted. If any path in a request is unknown, the whole request fails before anything is trashed. Only files are trashed, never folders. A file that is already gone is simply forgotten.
- The UI shows a confirmation dialog with the exact path or paths. It states that the file goes to the trash and that the track is removed from CueOn. Cancel has the default focus.
- No backup copy is made. The trash is the recovery path.

## Alternatives considered

- Permanent removal with `remove_file`: no recovery.
- A backup copy under the CueOn data directory: duplicates the trash and costs disk space for large audio files.

## Consequences

- Files in DJ software libraries that reference a trashed path show as missing there. CueOn does not check this.
- Trashing can fail on network drives or removable media with no system trash. The error is shown and nothing is recorded.
- Behaviour on macOS and Linux is not yet verified.

## Enforcement

- `arch-check` fails if the domain or app reach `trash`.
- `cargo deny` bans it outside `cue-on-fs`.
- A unit test asserts that delete refuses a path outside the library and trashes nothing.
