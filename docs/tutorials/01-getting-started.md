# Getting started with CueOn

This tutorial builds the command-line app and runs it against a folder of music. It takes about ten minutes.

## Prerequisites

- A Rust toolchain with `cargo` (install from https://rustup.rs)
- Git

## Step 1: Get the source

```bash
git clone <repository-url> cue-on
cd cue-on
```

## Step 2: Build the command-line app

```bash
cargo build -p cue-on-cli
```

The binary is `target/debug/cue-on`.

## Step 3: Check that the build works

```bash
cargo test -p cue-on-cli
```

## Step 4: Scan a music folder

Point the scanner at a folder of audio files:

```bash
./target/debug/cue-on scan ~/Music/DJ
```

## Step 5: List your library

```bash
./target/debug/cue-on list
```

## Step 6: See the available cue strategies

```bash
./target/debug/cue-on strategy list
```

A strategy decides where cues go on each track. The list shows the built-in strategies.

## Step 7: Make a playlist

```bash
./target/debug/cue-on playlist create "Warm-up"
```

## Next steps

- `cue-on undo` reverses the last write.
- `cue-on cues <title>` and `cue-on history <title>` show a track's cues and its change history.
- `cue-on import rekordbox-xml <file>` and `cue-on export rekordbox-xml <file>` move data to and from Rekordbox.
