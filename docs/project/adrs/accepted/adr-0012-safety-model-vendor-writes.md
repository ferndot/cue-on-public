# ADR-0012: Safety model for writes to DJ software

## Status

Accepted

- Date: 2026-10-29

## Context

Writes to DJ software libraries can destroy years of a user's work. Writes must therefore default to the safest behaviour.

## Decision

1. **Dry run first.** A dry run is the default for the first write per target application and library, for large plans (more than 50 tracks), and for destructive plans. A preview and diff are always shown. Confirmation is required for any replace or delete, for the first run per application and library, for more than 50 changed tracks, and for more than about 10% of the library. The first bulk apply writes one track, verifies it, then continues.
2. **Backup before every write.** Each write is preceded by a verbatim copy under the CueOn data directory (`<cue-on-data>/backups/<app>/<utc>-<run>/`), with a manifest of SHA-256 hashes. A backup counts only after it is re-read and verified. Backups are never written into vendor folders.
3. **Retention.** A backup is kept if it is among the last 10 runs or younger than 30 days. The newest verified pre-write backup is never deleted.
4. **Atomic writes** where the format allows: a temporary file on the same volume, then replace. SQLite targets use one transaction, with an integrity check and a schema-version gate, and never file replacement. A plan is refused if the target's hash has changed since it was made.
5. **Running-application guard.** Writes are refused while the target application is running. A failure to detect the process also refuses the write. There is no force override in v1. Plan-only mode and a re-check are offered instead. Process names are adapter data and can be overridden by the user. The guard does not apply to new-file targets, such as a Rekordbox XML export.
6. **Overwrite policy per marker kind.** Add markers only to empty hot-cue and loop slots. Keep occupied slots, memory cues and the main cue. Never write grid, BPM or key by default. Preserve unknown entries byte for byte. Replace only markers that CueOn owns.
7. **Serato specifics.** The database and crates files are always copied. Crates are not written in v1. Tag writes journal the original tag-block bytes and an audio-payload hash. A whole-file copy is opt-in only.
8. **Pipeline.** Plan (pure), then preview and diff, then apply, then verify by a round trip through the source port, then record.
9. **Events.** Every write records WritePlanned, BackupCreated, WriteApplied, WriteVerified, WriteFailed, WriteRolledBack and WriteUndone, with before and after hashes. A byte-level restore is used only if the target still matches the after hash. Otherwise undo is logical, driven by the event.

## Alternatives considered

- Relying on users to close their DJ software and make their own backups: not safe enough for the product's users.

## Consequences

- Safety is applied per target kind: XML file, audio tags, SQLite library, and encrypted SQLite library.
- A shared `SafeWriter` in the application layer takes a backup plan and a write plan from the adapter. Vendor paths stay in adapters (ADR-0003).
- Every sink pays for backup, verification and a diff step.
- Serato tag writes rewrite whole audio files. Library-wide Serato writes are not atomic as a set, so they need a write journal and crash recovery.
- The user must close the DJ application before a write.
- Re-runs need ownership tags or an event ledger to recognise CueOn's own markers.

## Enforcement

- Every sink adapter goes through the shared `SafeWriter`.
- A test asserts that no sink writes without a backup event.
