# ADR-0020: Key, energy and waveform analysis in pure Rust

## Status

Accepted

- Date: 2026-10-31

## Context

The library table and track view need a musical key, an energy score and a waveform for every track, including tracks with no vendor data.

## Decision

- `cue-on-app` gains `FeaturePort` and `analyze_features`.
- `cue-on-fs` gains `DspAnalyzer` (named "cue-on-dsp 1"). It decodes each track once through `beat_this::load_audio` (mono, 22.05 kHz) and computes three independent results, so a failure in one does not stop the others. It adds no new dependency: the FFT is a small radix-2 routine.
- **Key.** A chroma histogram (110 Hz to 2 kHz) is correlated with the 24 Krumhansl-Schmuckler profiles. The result is stored as a Camelot code such as "8A" (`KeyAnalyzed`).
- **Energy.** A score from 1 to 10, combining RMS loudness (60%, mapped from -30 to -6 dBFS) and mean spectral centroid (40%, mapped from 500 to 4000 Hz) (`EnergyAnalyzed`).
- **Waveform.** 1200 min/max pairs, scaled to -127..=127 (`WaveformAnalyzed`). Waveforms are stored as events rather than sidecar files, so there is one store to back up and keep in step with deletes.
- Each event carries the analyzer name and version. `scan_folder` runs `analyze_features` after the beat-grid run, with the same `analysis-progress` events. Parts that fail are not stored and are retried on the next run.

## Alternatives considered

- Essentia or libKeyFinder as in-process libraries: see ADR-0019.
- Sidecar waveform files: more code (paths, cleanup, atomic writes) for no gain at this size.

## Consequences

- Key accuracy on real music is not measured. There is no tuning correction or harmonic weighting.
- Energy is an absolute mapping, not relative to the library, so quiet masters score low.
- Tracks are decoded twice: once for features, and once for the beat grid.
- Move waveforms to sidecar files if the event table grows too large.

## Enforcement

- The `arch-check` bans on `beat-this` and `symphonia` below the adapter layer apply.
- The domain holds only the events and the read model.
