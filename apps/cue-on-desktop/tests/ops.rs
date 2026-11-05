mod common;
use common::*;
use cue_on_app::testkit::MemFiles;
use cue_on_app::{FixedProbe, FolderScanner, SafeWriter, ScanItem};
use cue_on_desktop::ops::{apply, export_rekordbox_xml, preview_apply, scan, strategies, undo};
use cue_on_domain::library::{Event, TrackMeta};
use std::path::Path;

const STRATEGY: &str = "phrases-16";
const OUT: &str = "out.xml";

fn writer<'a>(files: &'a MemFiles, probe: &'a FixedProbe) -> SafeWriter<'a> {
    SafeWriter {
        files,
        probe,
        backup_root: "backups".into(),
        stamp: "run".into(),
    }
}

#[test]
fn lists_the_builtin_strategy_names() {
    assert!(strategies().contains(&STRATEGY.to_string()));
}

#[test]
fn preview_reports_additions_without_recording() {
    let mut s = store(gridded_track("a.mp3", "A"));
    let report = preview_apply(&mut s, STRATEGY, None).unwrap();
    assert!(!report.tracks[0].add.is_empty());
    assert_eq!(s.0.len(), 2);
}

#[test]
fn apply_records_one_event_per_changed_track() {
    let mut s = store(gridded_track("a.mp3", "A"));
    apply(&mut s, STRATEGY, None).unwrap();
    assert_eq!(s.0.len(), 3);
}

#[test]
fn preview_keeps_cues_already_in_their_slot() {
    let mut events = gridded_track("a.mp3", "A");
    events.push(markers("a.mp3", vec![hot_cue(0)]));
    let report = preview_apply(&mut store(events), STRATEGY, None).unwrap();
    assert_eq!(report.tracks[0].kept[0].slot, Some(0));
}

#[test]
fn tracks_without_a_grid_are_counted() {
    let mut s = store(vec![discovered("a.mp3", "A")]);
    assert_eq!(preview_apply(&mut s, STRATEGY, None).unwrap().no_grid, 1);
}

#[test]
fn unknown_strategy_is_rejected_with_the_builtin_names() {
    let err = preview_apply(&mut store(vec![]), "nope", None).unwrap_err();
    assert!(err.contains(STRATEGY));
}

#[test]
fn export_reports_tracks_and_markers() {
    let mut s = store(vec![
        discovered("a.mp3", "A"),
        markers("a.mp3", vec![hot_cue(0)]),
    ]);
    let (files, probe) = (MemFiles::default(), FixedProbe(vec![]));
    let report = export_rekordbox_xml(&mut s, &writer(&files, &probe), OUT.as_ref()).unwrap();
    assert_eq!((report.tracks, report.markers), (1, 1));
}

#[test]
fn export_writes_the_file() {
    let mut s = store(vec![discovered("a.mp3", "A")]);
    let (files, probe) = (MemFiles::default(), FixedProbe(vec![]));
    export_rekordbox_xml(&mut s, &writer(&files, &probe), OUT.as_ref()).unwrap();
    assert!(files.get(OUT).is_some());
}

#[test]
fn export_is_refused_while_rekordbox_runs() {
    let mut s = store(vec![discovered("a.mp3", "A")]);
    let files = MemFiles::with(OUT, b"old");
    let probe = FixedProbe(vec!["Rekordbox".into()]);
    let err = export_rekordbox_xml(&mut s, &writer(&files, &probe), OUT.as_ref()).unwrap_err();
    assert!(err.contains("Close Rekordbox"));
}

#[test]
fn undo_restores_the_file_replaced_by_the_export() {
    let mut s = store(vec![discovered("a.mp3", "A")]);
    let files = MemFiles::with(OUT, b"old");
    let probe = FixedProbe(vec![]);
    let w = writer(&files, &probe);
    export_rekordbox_xml(&mut s, &w, OUT.as_ref()).unwrap();
    undo(&mut s, &w).unwrap();
    assert_eq!(files.get(OUT).unwrap(), b"old");
}

#[test]
fn undo_without_a_write_says_nothing_to_undo() {
    let (files, probe) = (MemFiles::default(), FixedProbe(vec![]));
    let err = undo(&mut store(vec![]), &writer(&files, &probe)).unwrap_err();
    assert_eq!(err, "nothing to undo");
}

fn two_gridded() -> Vec<Event> {
    let mut events = gridded_track("a.mp3", "A");
    events.extend(gridded_track("b.mp3", "B"));
    events
}

fn only(path: &str) -> Option<Vec<String>> {
    Some(vec![path.to_string()])
}

#[test]
fn preview_plans_only_the_selected_tracks() {
    let mut s = store(two_gridded());
    let report = preview_apply(&mut s, STRATEGY, only("b.mp3").as_deref()).unwrap();
    let paths: Vec<_> = report.tracks.iter().map(|t| t.path.as_str()).collect();
    assert_eq!(paths, ["b.mp3"]);
}

#[test]
fn apply_records_only_the_selected_tracks() {
    let mut s = store(two_gridded());
    apply(&mut s, STRATEGY, only("a.mp3").as_deref()).unwrap();
    assert_eq!(s.0.len(), 5);
}

#[test]
fn an_empty_selection_plans_nothing() {
    let mut s = store(two_gridded());
    let report = preview_apply(&mut s, STRATEGY, Some(&[])).unwrap();
    assert!(report.tracks.is_empty());
}

#[test]
fn selected_tracks_without_a_grid_are_still_counted() {
    let mut s = store(vec![discovered("a.mp3", "A"), discovered("b.mp3", "B")]);
    let report = preview_apply(&mut s, STRATEGY, only("a.mp3").as_deref()).unwrap();
    assert_eq!(report.no_grid, 1);
}

/// Scanner fake: `tracks` are found, `skipped` are unreadable.
struct FixedScan {
    tracks: Vec<&'static str>,
    skipped: Vec<&'static str>,
}

fn scanner(tracks: &[&'static str], skipped: &[&'static str]) -> FixedScan {
    FixedScan {
        tracks: tracks.to_vec(),
        skipped: skipped.to_vec(),
    }
}

impl FolderScanner for FixedScan {
    fn scan(&self, _: &Path) -> Result<Vec<ScanItem>, String> {
        let found = self.tracks.iter().map(|p| ScanItem::Track {
            path: (*p).into(),
            meta: TrackMeta {
                title: None,
                artist: None,
                duration_ms: DURATION_MS,
            },
        });
        let skipped = self
            .skipped
            .iter()
            .map(|p| ScanItem::Skipped { path: (*p).into() });
        Ok(found.chain(skipped).collect())
    }
}

#[test]
fn scan_counts_new_tracks_as_added() {
    let scanner = scanner(&["a.mp3", "b.mp3"], &[]);
    let dto = scan(&mut store(vec![]), &scanner, "music".as_ref()).unwrap();
    assert_eq!(dto.added, 2);
}

#[test]
fn scan_counts_known_tracks_as_unchanged() {
    let scanner = scanner(&["a.mp3"], &[]);
    let dto = scan(
        &mut store(vec![discovered("a.mp3", "A")]),
        &scanner,
        "music".as_ref(),
    )
    .unwrap();
    assert_eq!(dto.unchanged, 1);
}

#[test]
fn scan_lists_skipped_files() {
    let scanner = scanner(&[], &["x.txt"]);
    let dto = scan(&mut store(vec![]), &scanner, "music".as_ref()).unwrap();
    assert_eq!(dto.skipped, ["x.txt"]);
}

#[test]
fn scan_records_the_discovered_tracks() {
    let mut s = store(vec![]);
    scan(&mut s, &scanner(&["a.mp3"], &[]), "music".as_ref()).unwrap();
    assert_eq!(s.0.len(), 1);
}
