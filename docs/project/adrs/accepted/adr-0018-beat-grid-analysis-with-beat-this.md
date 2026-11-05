# ADR-0018: Beat grid analysis with beat-this

## Status

Accepted

- Date: 2026-10-31

## Context

Tracks without a vendor beat grid need one. In evaluation, stratum-dsp matched none of 10 reference tracks, while beat-this matched 7 of 10. The sample was small, and only 2 of the tracks were full-length.

## Decision

- `cue-on-fs` provides `BeatThisAnalyzer`, which implements `AnalysisPort` (ADR-0009) using the `beat-this` 1.1.0 crate. It uses the rten backend and decodes audio with symphonia 0.6 through its `decode` feature. Results are recorded in `GridAnalyzed` events that name "beat-this 1.1.0".
- BPM is the least-squares slope of beat time against beat index. The grid starts at the first downbeat and assumes four beats per bar.
- Model weights (`beat_this.onnx` and `mel_spectrogram.onnx`) are not committed to the repository or bundled in the installer. They are read from `CUE_ON_MODELS` or `<app data>/models`. Without them, each track is reported as `failed` and no grid is stored.
- The weights are downloaded on first run (ADR-0022).
- `scan_folder`, which is also used by the folder-change sync, starts `analyze_tracks` on a background thread. Only one run happens at a time. Progress is emitted as `analysis-progress` events `{path, state: started|done|failed, error}`. The store lock is held only while reading and appending.

## Alternatives considered

- stratum-dsp: failed the evaluation described above.
- Downloading weights on first run: deferred, then accepted in ADR-0022.

## Consequences

- Release builds do not include the weights. A first-run download provides them (ADR-0022).
- Accuracy is measured on only 2 full tracks. MP3 encoder delay is not corrected (about +15 ms observed).
- Failed tracks are retried on every scan.
- `cargo deny` has not yet been run against the new dependency tree (rten, rubato, symphonia 0.6).

## Enforcement

- `arch-check` bans `beat-this`, `rten` and `symphonia` below the domain and app.
- `deny.toml` restricts `beat-this` to `cue-on-fs`.
