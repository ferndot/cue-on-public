# ADR-0019: Out-of-process analysis tools

## Status

Accepted

- Date: 2026-10-31

## Context

Some useful analysers, such as Essentia, cannot be linked under ADR-0011. Running them as separate programs lets CueOn use them without linking their code.

## Decision

CueOn may run an external analysis tool only as a separate executable, launched as a child process. This is an exception to ADR-0011 for external tools only.

- Data is exchanged through command-line arguments, files, or JSON on stdout. CueOn never links, loads (dlopen, DLL, Python import) or embeds the tool's code, and imports none of its headers.
- The tool sits behind the ADR-0009 `AnalysisPort`, in an adapter in `cue-on-fs`. The JSON schema is CueOn's own, not the tool's internal types.
- No copyleft crate enters the Cargo dependency graph.

## Alternatives considered

- Use only permissive analysers (ADR-0018): the current default.
- Link Essentia as a library: excluded by ADR-0011.

## Consequences

- If a tool is bundled, the installer grows by its binary and libraries. The size is not measured.
- Essentia has no Windows prebuilt. Windows use needs a build of its extractors, and none exists yet.

## Enforcement

- cargo-deny keeps denying GPL and AGPL crates.
- `arch-check` (or a test) rejects any link to a bundled tool: no `-sys` crate and no libloading. The adapter uses only `std::process::Command`.
