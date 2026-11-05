# ADR-0009: Analysis port

## Status

Accepted

- Date: 2026-10-29

## Context

Beat, BPM and downbeat accuracy differs between algorithms, so the audio analyzer must be swappable.

## Decision

An application-layer `AnalysisPort` returns BPM, the beat grid, downbeats, optional phrase and energy anchors, a confidence score, and a source tag (computed, or vendor import). Vendor grids from imports are preferred when present.

Analysis results are recorded as events that name the analyzer and its version. Analysis outputs are anchors for strategies. Grid markers and phrases are also markers of their own kinds (ADR-0008).

## Alternatives considered

- Calling a DSP crate directly from the domain: violates ADR-0002.

## Consequences

- The first adapter is beat-this (ADR-0017).
- Further analyzers can be added without changing the domain.

## Enforcement

- No DSP crate is a dependency of the domain or application crates.
