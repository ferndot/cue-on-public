//! Driving app and composition root: the only place adapters meet the application layer.
use cue_on_app::{
    EventStore, FixedProbe, RunningAppProbe, SafeWriter, add_to_playlist, create_playlist,
    export_markers, import_markers, load_library, scan_folder, undo_last_write,
};
mod apply;
use cue_on_domain::library::{Event, track_id};
use cue_on_fs::{FsScanner, StdFs};
use cue_on_process::SysinfoProbe;
use cue_on_rekordbox_xml::RekordboxXml;
use cue_on_store_sqlite::SqliteStore;
use cue_on_strategy::{builtin, builtin_names};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn mmss(ms: u64) -> String {
    format!("{}:{:02}", ms / 60_000, ms / 1000 % 60)
}

/// Tests set `CUE_ON_TEST_RUNNING_APPS` (possibly empty) so they never read the real process list.
fn probe() -> Box<dyn RunningAppProbe> {
    match std::env::var("CUE_ON_TEST_RUNNING_APPS") {
        Ok(apps) => Box::new(FixedProbe(
            apps.split(',')
                .map(str::trim)
                .filter(|a| !a.is_empty())
                .map(str::to_string)
                .collect(),
        )),
        Err(_) => Box::new(SysinfoProbe),
    }
}

/// Backup folder name: UTC time plus nanoseconds, so two runs never share one.
fn stamp() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let (y, m, d) = civil(now.as_secs() / 86_400);
    let s = now.as_secs() % 86_400;
    format!(
        "{y:04}{m:02}{d:02}T{:02}{:02}{:02}Z-{:09}",
        s / 3600,
        s / 60 % 60,
        s % 60,
        now.subsec_nanos()
    )
}

/// Year, month, day for days since 1970-01-01 (Howard Hinnant's civil_from_days).
fn civil(days: u64) -> (i64, u64, u64) {
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u64;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u64;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

fn run(args: &[String]) -> Result<(), String> {
    // shortcut: db defaults to ./cue-on.db; move to the OS data dir with the desktop app.
    let db = std::env::var_os("CUE_ON_DB")
        .map(PathBuf::from)
        .unwrap_or("cue-on.db".into());
    let mut store = SqliteStore::open(&db)?;
    let probe = probe();
    let writer = SafeWriter {
        files: &StdFs,
        probe: probe.as_ref(),
        backup_root: db.parent().unwrap_or(Path::new("")).join("backups"),
        stamp: stamp(),
    };
    match args {
        [cmd, dir] if cmd == "scan" => {
            let r = scan_folder(&mut store, &FsScanner, dir.as_ref())?;
            println!(
                "{} added, {} already in library, {} skipped",
                r.added,
                r.unchanged,
                r.skipped.len()
            );
            r.skipped.iter().for_each(|p| println!("skipped: {p}"));
        }
        [cmd] if cmd == "list" => {
            let lib = load_library(&store)?;
            println!("{} tracks", lib.len());
            for (path, m) in lib.tracks() {
                let (t, a) = (
                    m.title.as_deref().unwrap_or("?"),
                    m.artist.as_deref().unwrap_or("?"),
                );
                println!("{} | {t} | {a} | {}", track_id(path), mmss(m.duration_ms));
            }
        }
        [cmd, kind, file] if cmd == "import" && kind == "rekordbox-xml" => {
            let r = import_markers(&mut store, &RekordboxXml, file.as_ref())?;
            println!(
                "{} added, {} already in library, {} markers imported, {} unsupported markers skipped, {} playlists imported",
                r.added, r.unchanged, r.markers, r.unsupported_markers, r.playlists
            );
            for name in &r.skipped_playlists {
                println!("skipped playlist {name:?}: already exists");
            }
            for (name, id) in &r.dropped_entries {
                println!(
                    "dropped entry from playlist {name:?}: TrackID {id} is not in the collection"
                );
            }
        }
        [cmd, kind, file] if cmd == "export" && kind == "rekordbox-xml" => {
            let r = export_markers(&mut store, &RekordboxXml, &writer, file.as_ref())?;
            let lost = if r.lost.is_empty() {
                "none".to_string()
            } else {
                r.lost
                    .iter()
                    .map(|(k, n)| format!("{k} x{n}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            println!(
                "{} tracks, {} markers written, lost: {lost}",
                r.tracks, r.markers
            );
        }
        [cmd, sub, name] if cmd == "playlist" && sub == "create" => {
            create_playlist(&mut store, name)?;
            println!("created playlist {name:?}");
        }
        [cmd, sub, name, ids @ ..] if cmd == "playlist" && sub == "add" && !ids.is_empty() => {
            let ids = ids
                .iter()
                .map(|i| i.parse().map_err(|_| format!("bad track id {i:?}")))
                .collect::<Result<Vec<u32>, String>>()?;
            add_to_playlist(&mut store, name, &ids)?;
            println!("added {} tracks to {name:?}", ids.len());
        }
        [cmd, sub] if cmd == "strategy" && sub == "list" => {
            for name in builtin_names() {
                let s = builtin(name).ok_or("unlisted built-in")??;
                println!("{name} v{}", s.version);
            }
        }
        [cmd, name, flags @ ..] if cmd == "apply" => apply::run(&mut store, name, flags)?,
        [cmd] if cmd == "undo" => {
            let file = undo_last_write(&mut store, &writer)?;
            println!("restored {}", file.display());
        }
        [cmd, title] if cmd == "cues" => {
            let lib = load_library(&store)?;
            let (path, _) = lib
                .tracks()
                .find(|(_, m)| m.title.as_deref() == Some(title))
                .ok_or(format!("no track titled {title:?}"))?;
            println!("TrackID {}", track_id(path));
            for m in lib.markers(path) {
                let slot = m.slot.map_or(String::new(), |s| format!(" {s}"));
                let mut secs = format!("{:.3}", m.start.micros as f64 / 1e6);
                if let Some(end) = &m.end {
                    secs += &format!("-{:.3}", end.micros as f64 / 1e6);
                }
                println!("{}{slot} | {secs} | {}", m.kind.as_str(), m.label);
            }
        }
        [cmd, title] if cmd == "history" => {
            let lib = load_library(&store)?;
            let (path, _) = lib
                .tracks()
                .find(|(_, m)| m.title.as_deref() == Some(title))
                .ok_or(format!("no track titled {title:?}"))?;
            for e in store.load_all()?.iter().filter(|e| e.stream_id() == path) {
                println!("{}", describe(e));
            }
        }
        _ => {
            return Err("usage: cue-on scan <folder> | list | import rekordbox-xml <file> | export rekordbox-xml <file> | playlist create <name> | playlist add <name> <track-id>... | cues <title> | strategy list | apply <strategy> --all [--dry-run] | undo  (db: $CUE_ON_DB)".into());
        }
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = run(&args) {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn describe(e: &Event) -> String {
    match e {
        Event::TrackDiscovered { .. } => "TrackDiscovered".into(),
        Event::MarkersImported { markers, .. } => format!("MarkersImported {}", markers.len()),
        Event::GridImported { .. } => "GridImported".into(),
        Event::GridAnalyzed { analyzer, .. } => format!("GridAnalyzed by {analyzer}"),
        Event::KeyAnalyzed { analyzer, .. } => format!("KeyAnalyzed by {analyzer}"),
        Event::GenreAnalyzed { analyzer, .. } => format!("GenreAnalyzed by {analyzer}"),
        Event::EnergyAnalyzed { analyzer, .. } => format!("EnergyAnalyzed by {analyzer}"),
        Event::WaveformAnalyzed { analyzer, .. } => format!("WaveformAnalyzed by {analyzer}"),
        Event::StrategyApplied {
            strategy, version, ..
        } => format!("StrategyApplied {strategy} v{version}"),
        Event::WriteApplied { target, .. } => format!("WriteApplied {target}"),
        Event::WriteUndone { target } => format!("WriteUndone {target}"),
        Event::TrackHidden { path } => format!("TrackHidden {path}"),
        Event::TrackUnhidden { path } => format!("TrackUnhidden {path}"),
        Event::TrackDeleted { path } => format!("TrackDeleted {path}"),
        Event::PlaylistCreated { name } => format!("PlaylistCreated {name}"),
        Event::PlaylistDeleted { name } => format!("PlaylistDeleted {name}"),
        Event::PlaylistTrackRemoved { name, path } => format!("PlaylistTrackRemoved {name} {path}"),
        Event::PlaylistTracksAdded { name, paths } => {
            format!("PlaylistTracksAdded {name} {}", paths.len())
        }
    }
}
