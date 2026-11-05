# ADR-0023: Mixed In Key tag import adapter

## Status

Accepted

- Date: 2026-11-01

## Context

Many DJs analyze their libraries with Mixed In Key (MIK), which writes key, energy and sometimes BPM into the audio file's tags. Re-analyzing a library that MIK has already analyzed gains nothing, and many DJs trust MIK's values. Tags written by another tool are a recognised source of analysis results under the analysis port (ADR-0009), which names "vendor import" as a source.

MIK writes to placements chosen by the user: key, tempo and energy into a custom Initial Key field; the comment field, prepended or overwriting; or the title, as a prefix or suffix. Energy can also be written to the Label field. The exact frame names are not yet confirmed, so the reader must handle more than one layout.

## Decision

- A vendor-import adapter reads key, energy and BPM from file tags through lofty (ADR-0013). It sits in the adapter layer, not in the domain or application layers (ADR-0003).
- Field mapping: read the Initial Key field, then the comment, then the title, according to the placement the user set. Camelot keys are accepted in those fields. Exact frame names are confirmed against test files written by MIK, not assumed.
- Key and energy are features, so the adapter sits behind the `FeaturePort` (ADR-0020), not the analysis port. `Features` gains optional `key_analyzer` and `energy_analyzer` fields, so each part names its own source. The MIK reader is wrapped as `TagFirst`, which prefers MIK's key and energy and records them under "mik-tags 1".
- Where MIK values are present, they are preferred over CueOn's own DSP estimates. Where they are absent, the DSP estimates are kept.
- The adapter writes nothing to audio files.

## Alternatives considered

- Parsing MIK's database or internal files: undocumented and tied to MIK's internals. Rejected.
- Ignoring vendor tags and always re-analyzing: wastes time and discards values the DJ already trusts.

## Consequences

- Libraries analyzed by MIK get key and energy without re-analysis.
- The adapter depends on MIK's tag layout. A MIK version change could move fields, so the tag mapping has its own tests against real MIK-tagged sample files.
- MIK's energy scale must be mapped to CueOn's 1 to 10 energy scale before the adapter ships. MIK's exact range is not verified.
- MIK's energy may disagree with CueOn's own estimate. CueOn does not verify the accuracy of MIK values.

## Enforcement

- The adapter lives in `crates/cue-on-fs`, or in a new adapter crate. It depends on the feature port, and the feature port does not depend on it.
- Tests use fixture files tagged by MIK. The mapping rules are pinned by those tests.
- No write path to audio files is added by this ADR. The safety model (ADR-0012) is unaffected.
