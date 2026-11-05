# ADR-0008: Canonical marker model and time units

## Status

Accepted

- Date: 2026-10-29

## Context

Vendors store positions in different units (decimal seconds, milliseconds, samples) and use different slot conventions. ADR-0003 makes the canonical model authoritative, so its units are fixed here.

## Decision

- Positions are signed 64-bit integer microseconds from the start of the decoded audio. A microsecond is finer than one sample frame at any sample rate below 500 kHz, so no vendor value loses precision in the canonical form.
- A position is `Position { micros: i64, raw_native: Option<(value, unit, sample_rate)> }`. Adapters convert on read and on write, and each adapter states its rounding bound. An unedited marker is written back from `raw_native`, unchanged.
- Adapters that need sample frames use the track's sample rate and reject a mismatch.
- The umbrella concept is *Marker*. A marker has a kind (HotCue, MemoryCue, Loop, GridMarker, FadeIn, FadeOut, LoadPoint, Phrase), a start, an optional end (required for Loop and Phrase), an optional slot, a colour (sRGB plus the nearest vendor palette index), a label, and a provenance (strategy id and version, or vendor import).
- Slots are 0-based and per kind. Hot-cue slots and loop slots are separate spaces.
- Track metadata (key, colour, rating, comment, tags, energy) are fields of the track, not markers.
- Unknown vendor kinds are kept as an opaque `VendorSpecific` marker, so round trips do not lose them.
- The MVP writes HotCue, MemoryCue and Loop. GridMarker is read-only. Grid writes are opt-in only.
- Adapters enforce vendor slot limits and report overflow. Colours are kept as RGB. Palettes are never converted silently.
- Rounding bounds: Serato 0.5 ms; Rekordbox XML 0.5 ms (three-decimal seconds); Engine and Mixxx half a sample; Traktor millisecond precision.

## Alternatives considered

- Samples at the source rate: exact, but couples the model to the decoder and breaks across re-encodes.
- Floating-point seconds: rounding drift in round trips.

## Consequences

- One unit, with losses that are bounded and reported.
- Engine and Mixxx edits round to the nearest sample.
- Provenance data adds storage.
- MP3 decoder-start offsets differ between applications. A cross-application check is needed before a write adapter for MP3 targets ships.
