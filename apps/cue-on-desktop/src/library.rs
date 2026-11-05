//! Library table query: filter, sort and window run here so the UI never holds 100k rows.
use cue_on_app::{EventStore, load_library};
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SortKey {
    #[default]
    Title,
    Path,
    Markers,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct LibraryQuery {
    pub filter: Option<String>,
    /// Only the tracks of this playlist.
    pub playlist: Option<String>,
    /// Also list hidden tracks, flagged.
    pub show_hidden: bool,
    pub sort: SortKey,
    pub descending: bool,
    pub offset: usize,
    pub limit: Option<usize>,
}

#[derive(Debug, Serialize)]
pub struct TrackRow {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub path: String,
    pub markers: usize,
    pub hidden: bool,
    pub key: Option<String>,
    pub bpm: Option<f64>,
    pub energy: Option<u8>,
}

#[derive(Debug, Serialize)]
pub struct LibraryPage {
    /// Rows matching the filter, before the window is applied.
    pub total: usize,
    pub rows: Vec<TrackRow>,
}

/// Shown when a file has no title tag, so every row has a name.
fn file_stem(path: &str) -> String {
    std::path::Path::new(path)
        .file_stem()
        .map_or_else(|| path.to_string(), |s| s.to_string_lossy().into_owned())
}

pub fn list_library(store: &dyn EventStore, q: &LibraryQuery) -> Result<LibraryPage, String> {
    let library = load_library(store)?;
    let needle = q.filter.as_deref().map(str::to_lowercase);
    let in_playlist = q.playlist.as_ref().map(|name| {
        library
            .playlists()
            .iter()
            .find(|(n, _)| n == name)
            .map_or(&[][..], |(_, paths)| paths.as_slice())
    });
    let mut rows: Vec<TrackRow> = library
        .all_tracks()
        .filter(|(path, _)| q.show_hidden || !library.is_hidden(path))
        .map(|(path, meta)| TrackRow {
            hidden: library.is_hidden(path),
            key: library.key(path).map(str::to_owned),
            bpm: library.grid(path).map(|g| g.bpm),
            energy: library.energy(path),
            title: Some(meta.title.clone().unwrap_or_else(|| file_stem(path))),
            artist: meta.artist.clone(),
            path: path.clone(),
            markers: library.markers(path).len(),
        })
        .filter(|r| in_playlist.is_none_or(|paths| paths.contains(&r.path)))
        .filter(|r| {
            needle.as_deref().is_none_or(|n| {
                r.path.to_lowercase().contains(n)
                    || r.title
                        .as_deref()
                        .is_some_and(|t| t.to_lowercase().contains(n))
            })
        })
        .collect();
    let lower_title = |r: &TrackRow| r.title.as_deref().unwrap_or_default().to_lowercase();
    match q.sort {
        SortKey::Title => rows.sort_by_key(lower_title),
        SortKey::Path => rows.sort_by(|a, b| a.path.cmp(&b.path)),
        SortKey::Markers => rows.sort_by_key(|r| r.markers),
    }
    if q.descending {
        rows.reverse();
    }
    let total = rows.len();
    let rows = rows
        .into_iter()
        .skip(q.offset)
        .take(q.limit.unwrap_or(usize::MAX))
        .collect();
    Ok(LibraryPage { total, rows })
}
