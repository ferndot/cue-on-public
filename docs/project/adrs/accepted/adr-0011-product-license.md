# ADR-0011: Product license

## Status

Accepted

- Date: 2026-10-30

## Context

Candidate crates are licensed under permissive terms, MPL-2.0, and GPL or AGPL. The product licence determines which dependencies can ship with it.

## Decision

CueOn is licensed under MPL-2.0.

- GPL and AGPL dependencies are not allowed. This excludes rbox, bliss-audio, aubio-rs, essentia, and the released triseratops 0.0.3 (AGPL-3.0-or-later). The unreleased triseratops `main` branch (MPL-2.0) may be reconsidered if it is released.
- Allowed: MIT, Apache-2.0, MPL-2.0, BSD-style and other permissive licences, after review of each new dependency.
- Dependencies licensed under MPL-2.0 keep their own files under MPL. Modifications to them must be published.

## Alternatives considered

- GPL-3.0-only: every candidate crate is usable, but the whole app would be GPL.
- Ethical-source licences (Hippocratic, ATR): not OSI-approved. ATR is pre-1.0.

## Consequences

- Serato tag parsing and any Rekordbox `master.db` support need CueOn's own parsers, because rbox and the released triseratops cannot be used.
- Analysis relies on permissive crates or on vendor beat grids. essentia is not used.
- The repository carries a LICENSE file (MPL-2.0) and a NOTICE file with third-party attributions.

## Enforcement

- The cargo-deny `licenses` allow-list in CI denies GPL, AGPL and LGPL unless a licence has been reviewed.
- No dependency under GPL or AGPL may be added without a superseding ADR.
