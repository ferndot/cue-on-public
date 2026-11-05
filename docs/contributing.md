# Contributing to CueOn

CueOn is a Rust workspace with a command-line app (`cue-on`) and a desktop app.

## Where things live

- `crates/`: the domain, application, and adapter crates. The domain is pure and does no I/O.
- `apps/cue-on-cli`: the command-line driving app.
- `apps/cue-on-desktop`: the desktop app (Tauri, Svelte frontend).
- `docs/tutorials/`: step-by-step lessons for new users.
- `docs/project/adrs/`: architecture decision records. Accepted records are binding. Read the relevant ones before a change to crate layout, dependencies, persistence or public interfaces.

## Before you change code

- Read `docs/project/adrs/REGISTRY.md` and any accepted record that covers your change.
- If a change conflicts with an accepted record, raise it in an issue first. Do not work around it.
- New significant decisions (a new major dependency, a new adapter, or a changed boundary) need a record. Draft it as proposed.

## Checks

```bash
cargo test --workspace --exclude cue-on-desktop
cargo check --workspace --exclude cue-on-desktop --all-targets
```

Dependencies are checked against the license policy in `deny.toml`. GPL and AGPL dependencies are not accepted in the core.

## Documentation

Keep the tutorials in step with the commands the CLI actually accepts. A change to a command's behaviour should update the matching tutorial in the same change.
