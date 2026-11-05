//! PLAYLISTS section: golden layout (matches fixture 07) and order preservation.
use cue_on_app::{ExportPlaylist, ExportTrack, MarkerSink, MarkerSource};
use cue_on_domain::library::TrackMeta;
use cue_on_rekordbox_xml::RekordboxXml;
use proptest::prelude::*;
use std::path::PathBuf;

fn tracks(n: usize) -> Vec<ExportTrack> {
    (1..=n)
        .map(|i| ExportTrack {
            id: i as u32,
            path: format!("C:/Music/{i}.mp3"),
            meta: TrackMeta {
                title: None,
                artist: None,
                duration_ms: 0,
            },
            markers: vec![],
        })
        .collect()
}

fn playlist(name: &str, ids: &[u32]) -> ExportPlaylist {
    ExportPlaylist {
        name: name.into(),
        tracks: ids.to_vec(),
    }
}

fn render_to_file(playlists: &[ExportPlaylist], n: usize, name: &str) -> (PathBuf, String) {
    let file = std::env::temp_dir().join(format!("cue-on-pl-{}-{name}", std::process::id()));
    let xml = RekordboxXml.render(&tracks(n), playlists).unwrap();
    std::fs::write(&file, &xml).unwrap();
    (file, String::from_utf8(xml).unwrap())
}

#[test]
fn playlists_section_matches_golden() {
    let (file, xml) = render_to_file(
        &[playlist("Intro loops", &[1, 3]), playlist("Empty", &[])],
        3,
        "golden",
    );
    std::fs::remove_file(file).ok();
    let section = &xml[xml.find("<PLAYLISTS>").unwrap()..];
    let golden = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden/playlists.xml");
    if std::env::var_os("GOLDEN_UPDATE").is_some() {
        std::fs::write(&golden, section).unwrap();
    }
    let want = std::fs::read_to_string(golden)
        .unwrap()
        .replace("\r\n", "\n");
    assert_eq!(section.replace("\r\n", "\n"), want);
}

proptest! {
    #[test]
    fn exported_order_equals_stored_order(ids in proptest::collection::vec(1u32..=5, 0..30)) {
        let (file, _) = render_to_file(&[playlist("P", &ids)], 5, "order");
        let back = RekordboxXml.read_playlists(&file).unwrap();
        std::fs::remove_file(file).ok();
        let want: Vec<String> = ids.iter().map(|i| format!("C:/Music/{i}.mp3")).collect();
        prop_assert_eq!(&back[0].paths, &want);
    }
}

#[test]
fn track_id_is_the_stored_id_not_the_position() {
    let mut ts = tracks(2);
    ts[0].id = 4_000_000;
    let xml = String::from_utf8(RekordboxXml.render(&ts[..1], &[]).unwrap()).unwrap();
    assert!(xml.contains("TrackID=\"4000000\""), "{xml}");
}
