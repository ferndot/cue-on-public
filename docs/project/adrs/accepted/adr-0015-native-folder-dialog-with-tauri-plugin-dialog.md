# ADR-0015: Native folder dialog with tauri-plugin-dialog

## Status

Accepted

- Date: 2026-10-31

## Context

Users add music source folders by typing a path. They should be able to pick a folder in the operating system's dialog.

## Decision

- Use the official `tauri-plugin-dialog` (MIT OR Apache-2.0) in `cue-on-desktop` only, the Tauri driving adapter (ADR-0005).
- Grant the capability `dialog:allow-open` to the main window.
- The frontend calls `plugin:dialog|open` through the existing `invoke` wrapper, so no npm package is added.
- Chosen folders are re-read through the existing `scan_folder` command at startup and when a folder is added. Changes on disk are handled by the folder watcher (ADR-0016).
- The folder list is a per-viewer preference, kept in localStorage.

## Alternatives considered

- `rfd`, called from a custom Rust command: one more crate, and hand-written window-parent handling.
- Typed paths: error-prone, and no browsing.

## Consequences

- One official dependency. No change to the domain or app layers.
- The folder list is not in the event store, so it does not follow the library database. It would need to move there if folders must survive a profile reset.
- Behaviour on macOS and Linux is not yet verified.

## Enforcement

- Only `cue-on-desktop` may depend on `tauri-plugin-dialog`. `arch-check` already bans I/O crates from the domain and app.
