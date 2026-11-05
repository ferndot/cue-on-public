mod common;
use common::*;
use cue_on_desktop::library::{LibraryQuery, SortKey, list_library};

fn titles(q: &LibraryQuery, events: Vec<cue_on_domain::library::Event>) -> Vec<Option<String>> {
    let page = list_library(&store(events), q).unwrap();
    page.rows.into_iter().map(|r| r.title).collect()
}

fn three_tracks() -> Vec<cue_on_domain::library::Event> {
    vec![
        discovered("/m/b.mp3", "Bravo"),
        discovered("/m/a.mp3", "alpha"),
        discovered("/m/c.mp3", "Charlie"),
        markers("/m/c.mp3", vec![hot_cue(0), hot_cue(1)]),
    ]
}

#[test]
fn rows_carry_title_path_and_marker_count() {
    let page = list_library(&store(three_tracks()), &LibraryQuery::default()).unwrap();
    let charlie = page.rows.iter().find(|r| r.path == "/m/c.mp3").unwrap();
    assert_eq!(charlie.title.as_deref(), Some("Charlie"));
    assert_eq!(charlie.markers, 2);
}

#[test]
fn sorts_by_title_ignoring_case() {
    let got = titles(&LibraryQuery::default(), three_tracks());
    assert_eq!(got, ["alpha", "Bravo", "Charlie"].map(|t| Some(t.into())));
}

#[test]
fn sorts_by_marker_count_descending() {
    let q = LibraryQuery {
        sort: SortKey::Markers,
        descending: true,
        ..Default::default()
    };
    assert_eq!(titles(&q, three_tracks())[0].as_deref(), Some("Charlie"));
}

#[test]
fn filter_matches_title_or_path_case_insensitively() {
    let q = LibraryQuery {
        filter: Some("BRAVO".into()),
        ..Default::default()
    };
    assert_eq!(titles(&q, three_tracks()), [Some("Bravo".to_string())]);
}

#[test]
fn page_reports_total_of_filtered_rows_not_of_the_window() {
    let q = LibraryQuery {
        offset: 1,
        limit: Some(1),
        ..Default::default()
    };
    let page = list_library(&store(three_tracks()), &q).unwrap();
    assert_eq!((page.total, page.rows.len()), (3, 1));
}

#[test]
fn window_starts_at_offset() {
    let q = LibraryQuery {
        offset: 2,
        ..Default::default()
    };
    assert_eq!(titles(&q, three_tracks()), [Some("Charlie".to_string())]);
}

#[test]
fn hidden_tracks_are_listed_only_when_asked() {
    let mut events = three_tracks();
    events.push(cue_on_domain::library::Event::TrackHidden {
        path: "/m/a.mp3".into(),
    });
    assert_eq!(titles(&LibraryQuery::default(), events.clone()).len(), 2);
    let q = LibraryQuery {
        show_hidden: true,
        ..Default::default()
    };
    let page = list_library(&store(events), &q).unwrap();
    assert_eq!(page.total, 3);
    assert!(page.rows.iter().any(|r| r.hidden && r.path == "/m/a.mp3"));
}
