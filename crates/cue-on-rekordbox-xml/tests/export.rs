//! Export round trip: read, write, read again.
use cue_on_app::{ExportTrack, MarkerSink, MarkerSource, SourceTrack};
use cue_on_domain::marker::{Marker, MarkerKind, Position};
use cue_on_rekordbox_xml::RekordboxXml;
use proptest::prelude::*;
use std::path::PathBuf;

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/rekordbox")
}

fn scratch(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("cue-on-export-{}-{name}", std::process::id()))
}

/// Carried markers and track identity survive read, write and read again unchanged.
fn assert_round_trip(src: &[SourceTrack], name: &str) {
    let file = scratch(name);
    let tracks: Vec<ExportTrack> = src
        .iter()
        .enumerate()
        .map(|(i, t)| ExportTrack {
            id: i as u32 + 1,
            path: t.path.clone(),
            meta: t.meta.clone(),
            markers: t.markers.clone(),
        })
        .collect();
    std::fs::write(&file, RekordboxXml.render(&tracks, &[]).unwrap()).unwrap();
    let back = RekordboxXml.read(&file).unwrap();
    std::fs::remove_file(&file).ok();
    assert_eq!(back.len(), src.len());
    for (a, b) in src.iter().zip(&back) {
        assert_eq!(a.meta, b.meta, "{name}");
        assert_eq!(a.markers, b.markers, "{name}: {}", a.path);
        if !a.path.starts_with("rekordbox-xml:") {
            assert_eq!(a.path, b.path, "{name}");
        }
    }
}

#[test]
fn fixture_corpus_round_trips() {
    let mut n = 0;
    for entry in std::fs::read_dir(fixtures()).unwrap() {
        let p = entry.unwrap().path();
        if p.extension().is_none_or(|e| e != "xml") {
            continue;
        }
        let xml = std::fs::read_to_string(&p).unwrap();
        let src = cue_on_rekordbox_xml::parse(&xml).unwrap();
        assert_round_trip(&src, p.file_stem().unwrap().to_str().unwrap());
        n += 1;
    }
    assert_eq!(n, 6);
}

fn cue(kind: MarkerKind, micros: i64, slot: Option<u8>) -> Marker {
    Marker {
        kind,
        start: Position {
            micros,
            raw_native: None,
        },
        end: None,
        slot,
        color: None,
        label: String::new(),
        vendor: "cue-on".into(),
    }
}

proptest! {
    #[test]
    fn hot_and_memory_cues_stay_distinct(
        hot in proptest::collection::btree_map(0u8..16, 0i64..600_000_000, 0..8),
        memory in proptest::collection::vec(0i64..600_000_000, 0..8),
        loops in proptest::collection::btree_map(0u8..8, (0i64..600_000_000, 1i64..60_000_000), 0..8),
    ) {
        let markers: Vec<Marker> = hot
            .iter()
            .map(|(slot, at)| cue(MarkerKind::HotCue, *at, Some(*slot)))
            .chain(memory.iter().map(|at| cue(MarkerKind::MemoryCue, *at, None)))
            .chain(loops.iter().map(|(slot, (at, len))| {
                let mut l = cue(MarkerKind::Loop, *at, Some(*slot));
                l.end = Some(Position { micros: at + len, raw_native: None });
                l
            }))
            .collect();
        let tracks = [ExportTrack {
            id: 1,
            path: "C:/Music/a.mp3".into(),
            meta: cue_on_domain::library::TrackMeta {
                title: None,
                artist: None,
                duration_ms: 0,
            },
            markers: markers.clone(),
        }];
        let file = scratch("kinds");
        std::fs::write(&file, RekordboxXml.render(&tracks, &[]).unwrap()).unwrap();
        let back = RekordboxXml.read(&file).unwrap();
        std::fs::remove_file(&file).ok();
        let summary = |ms: &[Marker]| -> Vec<_> {
            ms.iter().map(|m| (m.kind, m.slot, m.start.micros, m.end.as_ref().map(|e| e.micros))).collect()
        };
        prop_assert_eq!(summary(&back[0].markers), summary(&markers));
    }

    #[test]
    fn arbitrary_paths_round_trip(name in "[ -~é漢]{1,24}", secs in 0u64..100_000) {
        let src = [SourceTrack {
            path: format!("C:/Music/{name}.mp3"),
            meta: cue_on_domain::library::TrackMeta {
                title: Some(name.clone()),
                artist: None,
                duration_ms: secs * 1000,
            },
            grid: None,
            markers: vec![],
            unsupported_markers: 0,
        }];
        assert_round_trip(&src, "prop");
    }
}

#[test]
fn rejects_loops_with_bad_end_or_slot() {
    let loop_at = |slot, end: Option<i64>| {
        let mut l = cue(MarkerKind::Loop, 1_000_000, slot);
        l.end = end.map(|micros| Position {
            micros,
            raw_native: None,
        });
        l
    };
    let render = |m: Marker| {
        let meta = cue_on_domain::library::TrackMeta {
            title: None,
            artist: None,
            duration_ms: 0,
        };
        RekordboxXml.render(
            &[ExportTrack {
                id: 1,
                path: "C:/a.mp3".into(),
                meta,
                markers: vec![m],
            }],
            &[],
        )
    };
    for bad in [
        loop_at(Some(0), Some(1_000_000)),
        loop_at(Some(0), None),
        loop_at(Some(8), Some(2_000_000)),
    ] {
        assert!(render(bad).is_err());
    }
    assert!(render(loop_at(Some(7), Some(2_000_000))).is_ok());
}

#[test]
fn import_rejects_loops_with_bad_end_or_slot() {
    let parse = |attrs: &str| {
        let xml = format!(
            "<DJ_PLAYLISTS><COLLECTION><TRACK TrackID=\"1\"><POSITION_MARK Type=\"4\" Start=\"1.0\" {attrs}/></TRACK></COLLECTION></DJ_PLAYLISTS>"
        );
        cue_on_rekordbox_xml::parse(&xml)
    };
    assert!(parse("End=\"1.0\" Num=\"0\"").is_err());
    assert!(parse("End=\"2.0\" Num=\"8\"").is_err());
    assert!(parse("End=\"2.0\" Num=\"7\"").is_ok());
}
