# ADR-0020: First-run download of analysis weights

## Status

Accepted

- Date: 2026-11-01
- Supersedes (in part): ADR-0017, which required the weights to be copied in by hand.

## Context

ADR-0017 requires the analysis model weights to be copied into `<app data>/models` by hand. Without them, every track fails analysis silently. Users should not have to find and copy model files. Downloading on first run keeps the installer small and keeps large model files out of git.

## Decision

- On launch, if a required weight file is missing from `<app data>/models`, CueOn asks the user whether to download it.
- Only after consent does CueOn fetch the file from a fixed HTTPS URL. The URL and the expected SHA-256 hash must be pinned in the source before release.
- The download is verified against the pinned hash and written atomically: to a temporary file, then renamed. A mismatch deletes the download and reports an error.
- Analysis skips tracks until the weights are present. The library shows why.
- Network use is limited to that one download. There is no telemetry and no other request.
- The download runs through a port in `cue-on-fs`, the only crate permitted to perform I/O (ADR-0006). It is called from the desktop app's setup step.

## Alternatives considered

- Bundling the weights in the installer: about 84 MB larger, and the files need a build-time source outside git.
- Manual copy, as in ADR-0017: silent failure and a poor first run.

## Consequences

- Needs network access once, on first run, with the user's consent.
- The library should show "BPM unavailable: beat-this weights not installed" instead of failing silently. This is not yet implemented.
- A changed upstream file fails the hash check, so updates need a new pinned hash.

## Enforcement

- `arch-check` keeps the HTTP client in `cue-on-fs`.
- Any new HTTP crate is checked against `deny.toml`.
