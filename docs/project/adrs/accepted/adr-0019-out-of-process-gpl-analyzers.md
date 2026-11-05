# ADR-0019: Out-of-process GPL/AGPL analyzers

## Status

Accepted

- Date: 2026-10-31

## Context

ADR-0011 licenses CueOn under MPL-2.0 and excludes GPL and AGPL dependencies. That rules out some analyzers, such as Essentia (AGPL-3.0). Some of those tools are useful for analysis. CueOn may run such a tool as a separate program, which keeps the product's own licence unchanged.

## Decision

CueOn may use a GPL or AGPL analysis tool only as a separate executable, launched by CueOn as a child process.

- Data is exchanged through command-line arguments, files, or JSON on stdout. CueOn never links, loads (dlopen, DLL, Python import) or embeds the tool's code, and imports none of its headers.
- The tool sits behind the ADR-0009 `AnalysisPort`, in an adapter in `cue-on-fs`. The JSON schema is CueOn's own, not the tool's internal types.
- No GPL or AGPL crate enters the Cargo dependency graph, so the ADR-0011 cargo-deny ban is unchanged. This exception covers external executables only.
- Each such tool is listed in the NOTICE file by name, version and licence.

## Alternatives considered

- Keeping ADR-0011 as it is and using only permissive analyzers (ADR-0018).
- Making CueOn itself GPL or AGPL: rejected by ADR-0011.
- Linking the tool as a library: would make CueOn subject to AGPL.

## Consequences

- ADR-0011 is amended for these external tools only.
- If a tool is bundled, the exact corresponding source of the bundled binary (including any patches) is made available with the licence text. The NOTICE entry records the name, version, licence and upstream URL.
- Bundling grows the installer by the size of the binary and its libraries.
- If the tool is downloaded on first run instead, the source obligations apply to the download source, and the NOTICE entry and licence text still apply.
- A tool without a Windows build cannot be used on Windows.

## Enforcement

- `cargo deny` keeps banning GPL and AGPL crates.
- `arch-check`, or a test, rejects any link to a bundled tool: no `-sys` crate, no `libloading` of the tool. The adapter uses only `std::process::Command`.
