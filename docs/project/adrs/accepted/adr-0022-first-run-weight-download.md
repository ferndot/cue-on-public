# ADR-0022: First-run download of analysis weights

## Status

Accepted

- Date: 2026-11-01

## Context

ADR-0018 requires the analysis model weights to be copied into `<app data>/models` by hand. Without them, every track fails analysis silently. Users should not have to find and copy model files, and the model files should stay out of the installer and out of git.

## Decision

- On launch, if a required weight file is missing from `<app data>/models`, CueOn asks the user whether to download it.
- Only after consent does CueOn fetch the file from a fixed HTTPS URL. The URL and the expected SHA-256 hash must be pinned in the source before release.
- The download is verified against the pinned hash and written atomically: to a temporary file, then renamed. A mismatch deletes the download and reports an error.
- Analysis skips tracks until the weights are present. The library shows why.
- Network use is limited to that one download. There is no telemetry and no other request.
- The download runs through a port in `cue-on-fs`, the only crate permitted to perform I/O (ADR-0006). It is called from the desktop app's setup step.
- Weights are downloaded from the upstream source. Only weights whose licence has been cleared for distribution are used.

## Alternatives considered

- Bundling the weights in the installer: about 84 MB larger, and the files would need a build-time source outside git.
- Manual copy, as in ADR-0018: silent failure and a poor first run.

## Consequences

- Needs network access once, on first run, with the user's consent.
- The library should show "BPM unavailable: beat-this weights not installed" instead of failing silently. This is not yet implemented.
- A changed upstream file fails the hash check, so an update requires a new pinned hash.

## Enforcement

- `arch-check` keeps the HTTP client in `cue-on-fs`.
- Any new HTTP crate is checked against `deny.toml`.
