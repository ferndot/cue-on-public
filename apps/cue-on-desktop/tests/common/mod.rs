//! Event fixtures shared by the wrapper tests. Each test builds its own store.
#![allow(dead_code)]
use cue_on_app::testkit::MemStore;
use cue_on_domain::grid::Grid;
use cue_on_domain::library::{Event, TrackMeta};
use cue_on_domain::marker::{Marker, MarkerKind, Position};

pub const DURATION_MS: u64 = 600_000;

pub fn discovered(path: &str, title: &str) -> Event {
    Event::TrackDiscovered {
        path: path.into(),
        meta: TrackMeta {
            title: Some(title.into()),
            artist: None,
            duration_ms: DURATION_MS,
        },
    }
}

pub fn grid(path: &str) -> Event {
    Event::GridImported {
        path: path.into(),
        grid: Grid {
            first_downbeat_micros: 0,
            bpm: 120.0,
            beats_per_bar: 4,
        },
    }
}

pub fn hot_cue(slot: u8) -> Marker {
    Marker {
        kind: MarkerKind::HotCue,
        start: Position {
            micros: 1_000_000,
            raw_native: None,
        },
        end: None,
        slot: Some(slot),
        color: None,
        label: String::new(),
        vendor: "test".into(),
    }
}

pub fn markers(path: &str, markers: Vec<Marker>) -> Event {
    Event::MarkersImported {
        path: path.into(),
        markers,
    }
}

pub fn store(events: Vec<Event>) -> MemStore {
    MemStore(events)
}

/// One track with a beat grid, ready for a strategy.
pub fn gridded_track(path: &str, title: &str) -> Vec<Event> {
    vec![discovered(path, title), grid(path)]
}
