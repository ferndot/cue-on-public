mod common;
use common::*;
use cue_on_desktop::ops;
use cue_on_domain::library::Event;

fn two_tracks() -> Vec<Event> {
    vec![
        discovered("/m/a.mp3", "Alpha"),
        discovered("/m/b.mp3", "Bravo"),
    ]
}

#[test]
fn created_playlist_is_listed_with_its_tracks() {
    let mut s = store(two_tracks());
    ops::create_playlist(&mut s, "Warm-up").unwrap();
    ops::add_to_playlist(&mut s, "Warm-up", &["/m/b.mp3".into(), "/m/a.mp3".into()]).unwrap();
    let lists = ops::playlists(&s).unwrap();
    assert_eq!(lists.len(), 1);
    assert_eq!((lists[0].name.as_str(), lists[0].tracks), ("Warm-up", 2));
}

#[test]
fn adding_an_unknown_path_fails_and_stores_nothing() {
    let mut s = store(two_tracks());
    ops::create_playlist(&mut s, "P").unwrap();
    assert!(ops::add_to_playlist(&mut s, "P", &["/m/missing.mp3".into()]).is_err());
    assert_eq!(ops::playlists(&s).unwrap()[0].tracks, 0);
}

#[test]
fn track_detail_lists_markers_in_order() {
    let mut events = two_tracks();
    events.push(markers("/m/a.mp3", vec![hot_cue(0), hot_cue(1)]));
    let t = ops::track(&store(events), "/m/a.mp3").unwrap();
    assert_eq!(t.title.as_deref(), Some("Alpha"));
    assert_eq!(t.markers.len(), 2);
    assert_eq!(t.markers[1].slot, Some(1));
    assert_eq!(t.markers[0].kind, "HotCue");
}

#[test]
fn track_detail_rejects_unknown_path() {
    assert!(ops::track(&store(two_tracks()), "/m/nope.mp3").is_err());
}

#[test]
fn library_query_limits_rows_to_one_playlist() {
    use cue_on_desktop::library::{LibraryQuery, list_library};
    let mut s = store(two_tracks());
    ops::create_playlist(&mut s, "Set 1").unwrap();
    ops::add_to_playlist(&mut s, "Set 1", &["/m/b.mp3".into()]).unwrap();
    let q = LibraryQuery {
        playlist: Some("Set 1".into()),
        ..Default::default()
    };
    let page = list_library(&s, &q).unwrap();
    assert_eq!(page.total, 1);
    assert_eq!(page.rows[0].path, "/m/b.mp3");
}

#[test]
fn deleted_playlist_is_gone_and_its_tracks_stay() {
    let mut s = store(two_tracks());
    ops::create_playlist(&mut s, "Gone").unwrap();
    ops::add_to_playlist(&mut s, "Gone", &["/m/a.mp3".into()]).unwrap();
    ops::delete_playlist(&mut s, "Gone").unwrap();
    assert!(ops::playlists(&s).unwrap().is_empty());
    assert!(ops::delete_playlist(&mut s, "Gone").is_err());
    assert_eq!(
        ops::track(&s, "/m/a.mp3").unwrap().title.as_deref(),
        Some("Alpha")
    );
}
