//! Application layer: ports and use cases. Depends on domain only (ADR-0006).
use cue_on_domain::grid::Grid;
mod files;
mod playlist;
mod probe;
mod safe_write;
#[cfg(any(test, feature = "testkit"))]
pub mod testkit;
mod track;
mod undo;

pub use files::{FileStore, Trash};
pub use playlist::{add_to_playlist, create_playlist, delete_playlist, remove_from_playlist};
pub use probe::{FixedProbe, RunningAppProbe};
pub use safe_write::{SafeWriter, WriteRecord, sha256};
pub use track::{delete_tracks, set_hidden};
pub use undo::{pending_writes, undo_last_write};

use cue_on_domain::library::{Event, Library, TrackMeta, track_id};
use cue_on_domain::marker::{Marker, MarkerKind};
use std::collections::BTreeMap;
use std::path::Path;

mod analysis;
mod apply;
pub use analysis::{
    AnalysisPort, AnalysisState, AnalyzeReport, FeaturePort, Features, analyze_features,
    analyze_features_one, analyze_grid, needs_features, needs_grid,
    analyze_tracks,
};
pub use apply::{ApplyReport, TrackApply, apply_strategy, apply_strategy_with_progress};

pub trait EventStore {
    /// Appends `events` to `stream_id` after `expected_version` existing events.
    fn append(
        &mut self,
        stream_id: &str,
        expected_version: u64,
        events: &[Event],
    ) -> Result<(), String>;
    /// All events in global order.
    fn load_all(&self) -> Result<Vec<Event>, String>;
    /// Number of events already in `stream_id`; adapters should answer without loading everything.
    fn stream_len(&self, stream_id: &str) -> Result<u64, String> {
        Ok(self.load_all()?.iter().filter(|e| e.stream_id() == stream_id).count() as u64)
    }
}

pub enum ScanItem {
    Track { path: String, meta: TrackMeta },
    Skipped { path: String },
}

pub trait FolderScanner {
    fn scan(&self, dir: &Path) -> Result<Vec<ScanItem>, String>;
}

#[derive(Debug, Default, PartialEq)]
pub struct ScanReport {
    pub added: usize,
    pub unchanged: usize,
    pub skipped: Vec<String>,
}

pub fn scan_folder(
    store: &mut dyn EventStore,
    scanner: &dyn FolderScanner,
    dir: &Path,
) -> Result<ScanReport, String> {
    let mut library = Library::from_events(&store.load_all()?);
    let mut report = ScanReport::default();
    for item in scanner.scan(dir)? {
        match item {
            ScanItem::Skipped { path } => report.skipped.push(path),
            ScanItem::Track { path, .. } if library.contains(&path) => report.unchanged += 1,
            ScanItem::Track { path, meta } => {
                refuse_id_clash(&library, &path)?;
                let e = Event::TrackDiscovered { path, meta };
                store.append(e.stream_id(), 0, std::slice::from_ref(&e))?;
                library.apply(&e);
                report.added += 1;
            }
        }
    }
    Ok(report)
}

fn refuse_id_clash(library: &Library, path: &str) -> Result<(), String> {
    match library.id_clash(path) {
        Some(other) => Err(format!(
            "{path} and {other} share TrackID {}",
            track_id(path)
        )),
        None => Ok(()),
    }
}

/// One track as a marker source (DJ software export) describes it.
pub struct SourceTrack {
    pub path: String,
    pub meta: TrackMeta,
    /// The vendor's beat grid, when the export carries one.
    pub grid: Option<Grid>,
    pub markers: Vec<Marker>,
    /// Markers of kinds the MVP does not import (fades, load points, unknown codes).
    pub unsupported_markers: usize,
}

/// A playlist as a source file describes it: track paths in order.
pub struct SourcePlaylist {
    pub name: String,
    pub paths: Vec<String>,
    /// TrackIDs of entries the file lists but its collection lacks.
    pub missing: Vec<String>,
}

/// Port: reads tracks and markers from a DJ software export file (ADR-0003).
pub trait MarkerSource {
    /// Errors must name the line of the first problem; nothing is stored on error.
    fn read(&self, file: &Path) -> Result<Vec<SourceTrack>, String>;
    /// Playlists in file order; formats without playlists keep this default.
    fn read_playlists(&self, _file: &Path) -> Result<Vec<SourcePlaylist>, String> {
        Ok(vec![])
    }
}

#[derive(Debug, Default, PartialEq)]
pub struct ImportReport {
    pub added: usize,
    pub unchanged: usize,
    pub markers: usize,
    pub unsupported_markers: usize,
    pub playlists: usize,
    /// Names of playlists left alone because the library already has one of that name.
    pub skipped_playlists: Vec<String>,
    /// Playlist entries not imported, as (playlist name, TrackID or path).
    pub dropped_entries: Vec<(String, String)>,
}

// shortcut: a track already in the library is left untouched (its markers are not merged);
// upgrade when re-import / conflict policy (ADR-0012) is designed.
pub fn import_markers(
    store: &mut dyn EventStore,
    source: &dyn MarkerSource,
    file: &Path,
) -> Result<ImportReport, String> {
    let tracks = source.read(file)?;
    let playlists = source.read_playlists(file)?;
    let mut library = Library::from_events(&store.load_all()?);
    let mut report = ImportReport::default();
    for t in tracks {
        report.unsupported_markers += t.unsupported_markers;
        if library.contains(&t.path) {
            report.unchanged += 1;
            continue;
        }
        refuse_id_clash(&library, &t.path)?;
        let mut events = vec![Event::TrackDiscovered {
            path: t.path.clone(),
            meta: t.meta,
        }];
        if let Some(grid) = t.grid {
            events.push(Event::GridImported {
                path: t.path.clone(),
                grid,
            });
        }
        if !t.markers.is_empty() {
            report.markers += t.markers.len();
            events.push(Event::MarkersImported {
                path: t.path.clone(),
                markers: t.markers,
            });
        }
        store.append(&t.path, 0, &events)?;
        events.iter().for_each(|e| library.apply(e));
        report.added += 1;
    }
    for p in playlists {
        if library.playlists().iter().any(|(n, _)| *n == p.name) {
            report.skipped_playlists.push(p.name);
            continue;
        }
        let (paths, gone): (Vec<_>, Vec<_>) =
            p.paths.into_iter().partition(|x| library.contains(x));
        let dropped = gone.into_iter().chain(p.missing);
        report
            .dropped_entries
            .extend(dropped.map(|x| (p.name.clone(), x)));
        let events = [
            Event::PlaylistCreated {
                name: p.name.clone(),
            },
            Event::PlaylistTracksAdded {
                name: p.name,
                paths,
            },
        ];
        store.append(events[0].stream_id(), 0, &events)?;
        events.iter().for_each(|e| library.apply(e));
        report.playlists += 1;
    }
    Ok(report)
}

pub fn load_library(store: &dyn EventStore) -> Result<Library, String> {
    Ok(Library::from_events(&store.load_all()?))
}

/// One library track as a marker sink (DJ software format) receives it.
pub struct ExportTrack {
    /// Stable TrackID, the same for a path in every export.
    pub id: u32,
    pub path: String,
    pub meta: TrackMeta,
    pub markers: Vec<Marker>,
}

/// A playlist to export: stable TrackIDs (`track_id`), in order.
pub struct ExportPlaylist {
    pub name: String,
    pub tracks: Vec<u32>,
}

/// Port: renders tracks and markers as a DJ software export file (ADR-0003).
pub trait MarkerSink {
    /// Whether the format can carry this marker kind; others go to the loss report.
    fn carries(&self, kind: MarkerKind) -> bool;
    /// The DJ app that reads this format; its running state guards writes (ADR-0012).
    fn app(&self) -> &str;
    fn render(
        &self,
        tracks: &[ExportTrack],
        playlists: &[ExportPlaylist],
    ) -> Result<Vec<u8>, String>;
}

#[derive(Debug, Default, PartialEq)]
pub struct ExportReport {
    pub tracks: usize,
    pub markers: usize,
    /// Markers not written, counted per kind name.
    pub lost: BTreeMap<&'static str, usize>,
}

/// Records `event` in its stream after the stream's existing events.
fn append_event(store: &mut dyn EventStore, event: &Event) -> Result<(), String> {
    let stream = event.stream_id();
    let version = store.stream_len(stream)?;
    store.append(stream, version, std::slice::from_ref(event))
}

pub fn export_markers(
    store: &mut dyn EventStore,
    sink: &dyn MarkerSink,
    writer: &SafeWriter,
    file: &Path,
) -> Result<ExportReport, String> {
    export_scoped(store, sink, writer, file, Scope::Library)
}

/// Exports only the named playlists: their tracks, and just those playlists in the file.
pub fn export_playlists(
    store: &mut dyn EventStore,
    sink: &dyn MarkerSink,
    writer: &SafeWriter,
    file: &Path,
    names: &[String],
) -> Result<ExportReport, String> {
    export_scoped(store, sink, writer, file, Scope::Playlists(names))
}

/// Exports only the given tracks, with no playlists in the file.
pub fn export_tracks(
    store: &mut dyn EventStore,
    sink: &dyn MarkerSink,
    writer: &SafeWriter,
    file: &Path,
    paths: &[String],
) -> Result<ExportReport, String> {
    export_scoped(store, sink, writer, file, Scope::Tracks(paths))
}

#[derive(Clone, Copy)]
enum Scope<'a> {
    Library,
    Playlists(&'a [String]),
    Tracks(&'a [String]),
}

fn export_scoped(
    store: &mut dyn EventStore,
    sink: &dyn MarkerSink,
    writer: &SafeWriter,
    file: &Path,
    scope: Scope<'_>,
) -> Result<ExportReport, String> {
    let library = load_library(store)?;
    let mut report = ExportReport::default();
    let mut tracks = Vec::new();
    if let Scope::Playlists(names) = scope {
        for name in names {
            if !library.playlists().iter().any(|(n, _)| n == name) {
                return Err(format!("no playlist named {name:?}"));
            }
        }
    }
    let in_scope = |path: &str| match scope {
        Scope::Library => true,
        Scope::Playlists(names) => library
            .playlists()
            .iter()
            .any(|(n, paths)| names.contains(n) && paths.iter().any(|p| p == path)),
        Scope::Tracks(paths) => paths.iter().any(|p| p == path),
    };
    for (path, meta) in library.tracks() {
        if !in_scope(path) {
            continue;
        }
        let mut markers = Vec::new();
        for m in library.markers(path) {
            if sink.carries(m.kind) {
                markers.push(m.clone());
            } else {
                *report.lost.entry(m.kind.as_str()).or_default() += 1;
            }
        }
        report.markers += markers.len();
        tracks.push(ExportTrack {
            id: track_id(path),
            path: path.clone(),
            meta: meta.clone(),
            markers,
        });
    }
    let playlists: Vec<ExportPlaylist> = library
        .playlists()
        .iter()
        .filter(|(name, _)| match scope {
            Scope::Library => true,
            Scope::Playlists(names) => names.contains(name),
            Scope::Tracks(_) => false,
        })
        .map(|(name, paths)| ExportPlaylist {
            name: name.clone(),
            tracks: paths
                .iter()
                .filter(|p| !library.is_hidden(p))
                .map(|p| track_id(p))
                .collect(),
        })
        .collect();
    report.tracks = tracks.len();
    let bytes = sink.render(&tracks, &playlists)?;
    let record = writer.write(file, &bytes, sink.app(), "exporting")?;
    append_event(
        store,
        &Event::WriteApplied {
            target: file.to_string_lossy().into_owned(),
            app: sink.app().to_string(),
            backup: record.backup.map(|p| p.to_string_lossy().into_owned()),
            before_sha256: record.before_sha256,
            after_sha256: record.after_sha256,
        },
    )?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::{MemFiles, MemStore};
    use proptest::prelude::*;

    struct Fixed(Vec<String>);
    impl FolderScanner for Fixed {
        fn scan(&self, _: &Path) -> Result<Vec<ScanItem>, String> {
            Ok(self
                .0
                .iter()
                .map(|p| ScanItem::Track {
                    path: p.clone(),
                    meta: TrackMeta {
                        title: None,
                        artist: None,
                        duration_ms: 1,
                    },
                })
                .collect())
        }
    }

    proptest! {
        #[test]
        fn rescanning_is_idempotent(paths in proptest::collection::vec("[a-c]{1,3}", 0..20)) {
            let mut store = MemStore::default();
            let scanner = Fixed(paths);
            scan_folder(&mut store, &scanner, Path::new(".")).unwrap();
            let first = load_library(&store).unwrap().len();
            let second = scan_folder(&mut store, &scanner, Path::new(".")).unwrap();
            prop_assert_eq!(second.added, 0);
            prop_assert_eq!(load_library(&store).unwrap().len(), first);
        }
    }

    #[test]
    fn scan_order_does_not_change_track_ids() {
        let ids = |paths: &[&str]| {
            let mut store = MemStore::default();
            let scanner = Fixed(paths.iter().map(|p| p.to_string()).collect());
            scan_folder(&mut store, &scanner, Path::new(".")).unwrap();
            let lib = load_library(&store).unwrap();
            lib.tracks()
                .map(|(p, _)| (p.clone(), track_id(p)))
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(&["x", "y", "z"]), ids(&["z", "x", "y"]));
    }

    struct HotCuesOnly;
    impl MarkerSink for HotCuesOnly {
        fn carries(&self, kind: MarkerKind) -> bool {
            kind == MarkerKind::HotCue
        }
        fn app(&self) -> &str {
            "Test"
        }
        fn render(&self, _: &[ExportTrack], _: &[ExportPlaylist]) -> Result<Vec<u8>, String> {
            Ok(b"xml".to_vec())
        }
    }

    #[test]
    fn export_counts_markers_the_sink_does_not_carry() {
        use cue_on_domain::marker::Position;
        let pos = || Position {
            micros: 1,
            raw_native: None,
        };
        let marker = |kind| Marker {
            kind,
            start: pos(),
            end: None,
            slot: None,
            color: None,
            label: String::new(),
            vendor: "test".into(),
        };
        let mut store = MemStore(vec![
            Event::TrackDiscovered {
                path: "a".into(),
                meta: TrackMeta {
                    title: None,
                    artist: None,
                    duration_ms: 1,
                },
            },
            Event::MarkersImported {
                path: "a".into(),
                markers: vec![
                    marker(MarkerKind::HotCue),
                    marker(MarkerKind::Loop),
                    marker(MarkerKind::Loop),
                ],
            },
        ]);
        let files = MemFiles::default();
        let probe = FixedProbe(vec![]);
        let writer = SafeWriter {
            files: &files,
            probe: &probe,
            backup_root: "backups".into(),
            stamp: "run".into(),
        };
        let r = export_markers(&mut store, &HotCuesOnly, &writer, Path::new("out.xml")).unwrap();
        assert_eq!(r.tracks, 1);
        assert_eq!(r.markers, 1);
        assert_eq!(r.lost, BTreeMap::from([("Loop", 2)]));
    }
}
