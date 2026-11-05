# ADR-0011: Dependency policy

## Status

Accepted

- Date: 2026-10-30

## Context

Some candidate crates and analysis tools carry copyleft terms. Linking them into the core would constrain how the application is built and shipped.

## Decision

- Crates linked into CueOn must be permissive. Accepted families are MIT, Apache-2.0, BSD, ISC and MPL-2.0. Each new dependency is reviewed when it is added.
- GPL and AGPL crates are not linked into CueOn. This excludes rbox, bliss-audio, aubio-rs, essentia, and triseratops 0.0.3.
- Copyleft analysis tools may run only as external processes, under ADR-0019.
- Serato tag parsing and Rekordbox `master.db` support use CueOn's own parsers, because rbox and triseratops cannot be linked.
- Analysis uses permissive crates or vendor beat grids.

## Alternatives considered

- Linking GPL-licensed crates into the core: rejected, because copyleft would then apply to the whole application.

## Consequences

- Some formats need in-house parsers, and some analysis needs a permissive alternative or vendor data.

## Enforcement

- cargo-deny denies GPL, AGPL and LGPL crates in CI unless the licence has been reviewed.
- Adding a GPL or AGPL crate requires a superseding ADR.
