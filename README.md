# CueOn

CueOn places cue points across a DJ music library. It reads a collection, analyses each track
(tempo, beat grid, key, energy, waveform and genre), applies a cue strategy to every track or a
selection, previews the result, and writes it back to the DJ application's library file.

## What it does

- Scans music folders and reads title, artist and duration from tags.
- Imports Rekordbox XML collections, including tracks, hot cues, memory cues, loops and playlists.
- Analyses tracks: beat grid, key, energy, waveform and genre.
- Applies cue strategies. A strategy is a user-editable TOML file. Built-in strategies ship with
  the program and use the same format.
- Previews a strategy before it is applied, then applies it with a backup and undo.
- Exports cues and playlists to Rekordbox XML, and reports anything the target format cannot hold.
- Organises playlists and hides or trashes tracks from inside CueOn.

Each DJ application is implemented as an adapter behind ports, so support for other formats can be
added without changing the core. Rekordbox XML is the format supported today.

## Components

| Path | Contents |
|---|---|
| `apps/cue-on-desktop` | Desktop application (Tauri 2 with a Svelte frontend) |
| `apps/cue-on-cli` | Command-line interface, binary `cue-on` |
| `crates/` | Domain, application, adapter and strategy crates (Rust) |
| `docs/project/adrs/` | Architecture decision records |

## Building

Requirements:

- A stable Rust toolchain that supports edition 2024.
- For the desktop application: Node.js, pnpm, and the
  [Tauri prerequisites](https://tauri.app/start/prerequisites/) for your platform.

Build the command-line interface:

```sh
cargo build --release -p cue-on-cli
```

Run the desktop application:

```sh
pnpm -C apps/cue-on-desktop/frontend install
pnpm -C apps/cue-on-desktop/frontend build
cargo run -p cue-on-desktop
```

On first run the desktop application asks before it downloads the analysis model files it needs.

## License

CueOn is licensed under the Mozilla Public License 2.0. See [LICENSE](LICENSE). Third-party
components are listed in [NOTICE](NOTICE).
