# ADR-0021: Genre estimation with PANNs CNN14

## Status

Accepted

- Date: 2026-10-31

## Context

The library shows no genre for tracks. PANNs CNN14, an AudioSet tagger, is used to estimate genre.

## Decision

- `DspAnalyzer` (`FeaturePort`, in `cue-on-fs`) also classifies genre.
- It decodes audio to 32 kHz mono and takes up to three 10-second clips spread across the track. It computes the PANNs log-mel spectrogram (1024-point FFT, hop 320, 64 Slaney mel bands, 50 to 14000 Hz). It runs `cnn14.onnx` through rten, the runtime already used by beat-this, so no new dependency is added. It averages the 527 AudioSet scores.
- The scores are mapped to House, Techno, Drum and Bass, Hip Hop, Rock, Pop, Electronic and Other by one table in `crates/cue-on-fs/src/genre.rs`, which names the source label on each line. For each CueOn genre, the strongest source label counts. A specific genre beats Electronic when it reaches half of the best score. Below 0.05, the result is Other.
- The result is stored as `GenreAnalyzed {path, genre, confidence, analyzer: "panns-cnn14 1"}`.
- The ONNX file is not in git. It is read from `CUE_ON_MODELS` or `<app data>/models` as `cnn14.onnx`. Without it, the genre part of each track fails. Other features are unaffected, and genre is retried on the next run.
- The weights are downloaded on first run (ADR-0022).

## Alternatives considered

- Essentia's genre models: not used.
- Shipping the model in the installer: about 323 MB. First-run download is used instead (ADR-0022).

## Consequences

- Accuracy is not measured. AudioSet has no clean House and Techno split, and the half-score rule is a judgement. A spot check on two demo tracks gave Techno 0.16 and House 0.24.
- Analysis takes about 0.8 s per track in release builds on the development machine.
- The model is f32 and large. Quantising it would reduce its size.

## Enforcement

- `arch-check` already bans `rten`, `beat-this` and `symphonia` below the domain and app.
- `deny.toml` restricts `beat-this` to `cue-on-fs`.
