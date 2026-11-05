//! Library context: tracks the user has added, derived from events (ADR-0002).
use crate::grid::Grid;
use crate::marker::Marker;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq)]
pub struct TrackMeta {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    TrackDiscovered {
        path: String,
        meta: TrackMeta,
    },
    MarkersImported {
        path: String,
        markers: Vec<Marker>,
    },
    GridImported {
        path: String,
        grid: Grid,
    },
    /// A grid computed by an analyzer (ADR-0009); `analyzer` is its name and version.
    GridAnalyzed {
        path: String,
        grid: Grid,
        analyzer: String,
    },
    /// Musical key as a Camelot code such as "8A"; `analyzer` is its name and version.
    KeyAnalyzed {
        path: String,
        key: String,
        analyzer: String,
    },
    /// Top genre label with its model confidence (0..1); `analyzer` is its name and version.
    GenreAnalyzed {
        path: String,
        genre: String,
        confidence: f32,
        analyzer: String,
    },
    /// Energy score 1-10.
    EnergyAnalyzed {
        path: String,
        energy: u8,
        analyzer: String,
    },
    /// Min/max amplitude per bin, interleaved and scaled to -127..=127, for drawing the track.
    WaveformAnalyzed {
        path: String,
        peaks: Vec<i8>,
        analyzer: String,
    },
    /// `version` is the strategy content version the markers were placed with.
    StrategyApplied {
        path: String,
        strategy: String,
        version: u32,
        markers: Vec<Marker>,
    },
    /// A file written for a DJ app (ADR-0011). `backup` is the copy taken before the write.
    WriteApplied {
        target: String,
        app: String,
        backup: Option<String>,
        before_sha256: Option<String>,
        after_sha256: String,
    },
    /// The last applied write was undone by restoring its backup.
    WriteUndone {
        target: String,
    },
    PlaylistCreated {
        name: String,
    },
    /// Appends track paths to the playlist, in order.
    PlaylistTracksAdded {
        name: String,
        paths: Vec<String>,
    },
    /// Removes the playlist; its tracks stay in the library.
    PlaylistDeleted {
        name: String,
    },
    /// Takes every occurrence of the track out of the playlist.
    PlaylistTrackRemoved {
        name: String,
        path: String,
    },
    /// The track disappears from CueOn's views, strategies and exports; the file is untouched.
    TrackHidden {
        path: String,
    },
    TrackUnhidden {
        path: String,
    },
    /// The track's file was moved to the system trash; CueOn forgets the track.
    TrackDeleted {
        path: String,
    },
}

impl Event {
    /// One stream per track (ADR-0007); a track's identity is its path, a write's its target.
    // shortcut: path is identity, so a moved file is a new track; upgrade to a content hash
    // when relink/dedupe is built.
    pub fn stream_id(&self) -> &str {
        match self {
            Event::TrackDiscovered { path, .. }
            | Event::KeyAnalyzed { path, .. }
            | Event::GenreAnalyzed { path, .. }
            | Event::EnergyAnalyzed { path, .. }
            | Event::WaveformAnalyzed { path, .. }
            | Event::MarkersImported { path, .. }
            | Event::GridImported { path, .. }
            | Event::GridAnalyzed { path, .. }
            | Event::StrategyApplied { path, .. }
            | Event::TrackHidden { path }
            | Event::TrackUnhidden { path }
            | Event::TrackDeleted { path } => path,
            Event::WriteApplied { target, .. } | Event::WriteUndone { target } => target,
            // shortcut: a playlist's stream is its bare name, so one named like a track path collides; prefix streams when playlists can be renamed.
            Event::PlaylistCreated { name }
            | Event::PlaylistTracksAdded { name, .. }
            | Event::PlaylistDeleted { name }
            | Event::PlaylistTrackRemoved { name, .. } => name,
        }
    }
}

/// Read model: folds events into the track list, ordered by path.
#[derive(Debug, Default)]
pub struct Library {
    tracks: BTreeMap<String, TrackMeta>,
    markers: BTreeMap<String, Vec<Marker>>,
    grids: BTreeMap<String, Grid>,
    keys: BTreeMap<String, String>,
    genres: BTreeMap<String, (String, f32)>,
    energies: BTreeMap<String, u8>,
    waveforms: BTreeMap<String, Vec<i8>>,
    /// Playlists in creation order, each with its track paths in order.
    playlists: Vec<(String, Vec<String>)>,
    /// Track id to path; ids are a function of the path, so this only detects clashes.
    ids: BTreeMap<u32, String>,
    hidden: BTreeSet<String>,
}

/// Stable TrackID: FNV-1a of the track key (normalized path) cut to 31 bits, never 0.
/// A function of the key alone, so it is the same for every source and every scan order.
// shortcut: 31 bits clash at about 1% for 10k tracks; clashes are refused (`id_clash`),
// upgrade to a stored id when that bites.
pub fn track_id(path: &str) -> u32 {
    let h = path.bytes().fold(0x811c_9dc5_u32, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    });
    (h & 0x7fff_ffff).max(1)
}

impl Library {
    pub fn from_events(events: &[Event]) -> Self {
        let mut lib = Self::default();
        for e in events {
            lib.apply(e);
        }
        lib
    }

    pub fn apply(&mut self, event: &Event) {
        match event {
            Event::TrackDiscovered { path, meta } => {
                // First discovery wins; re-scanning never rewrites a known track.
                self.tracks
                    .entry(path.clone())
                    .or_insert_with(|| meta.clone());
                self.ids
                    .entry(track_id(path))
                    .or_insert_with(|| path.clone());
            }
            Event::MarkersImported { path, markers }
            | Event::StrategyApplied { path, markers, .. } => {
                self.markers
                    .entry(path.clone())
                    .or_default()
                    .extend(markers.iter().cloned());
            }
            Event::GridImported { path, grid } | Event::GridAnalyzed { path, grid, .. } => {
                self.grids.insert(path.clone(), grid.clone());
            }
            Event::KeyAnalyzed { path, key, .. } => {
                self.keys.insert(path.clone(), key.clone());
            }
            Event::GenreAnalyzed { path, genre, confidence, .. } => {
                self.genres.insert(path.clone(), (genre.clone(), *confidence));
            }
            Event::EnergyAnalyzed { path, energy, .. } => {
                self.energies.insert(path.clone(), *energy);
            }
            Event::WaveformAnalyzed { path, peaks, .. } => {
                self.waveforms.insert(path.clone(), peaks.clone());
            }
            Event::PlaylistCreated { name } => self.playlists.push((name.clone(), vec![])),
            Event::PlaylistTracksAdded { name, paths } => {
                if let Some((_, tracks)) = self.playlists.iter_mut().find(|(n, _)| n == name) {
                    tracks.extend(paths.iter().cloned());
                }
            }
            Event::PlaylistTrackRemoved { name, path } => {
                if let Some((_, tracks)) = self.playlists.iter_mut().find(|(n, _)| n == name) {
                    tracks.retain(|t| t != path);
                }
            }
            Event::PlaylistDeleted { name } => self.playlists.retain(|(n, _)| n != name),
            Event::TrackHidden { path } => {
                self.hidden.insert(path.clone());
            }
            Event::TrackUnhidden { path } => {
                self.hidden.remove(path);
            }
            Event::TrackDeleted { path } => {
                self.tracks.remove(path);
                self.markers.remove(path);
                self.grids.remove(path);
                self.keys.remove(path);
                self.genres.remove(path);
                self.energies.remove(path);
                self.waveforms.remove(path);
                self.hidden.remove(path);
                self.ids.remove(&track_id(path));
                self.playlists
                    .iter_mut()
                    .for_each(|(_, t)| t.retain(|p| p != path));
            }
            // Writes change files on disk, not the library's tracks or markers.
            Event::WriteApplied { .. } | Event::WriteUndone { .. } => {}
        }
    }

    pub fn contains(&self, path: &str) -> bool {
        self.tracks.contains_key(path)
    }

    /// Visible tracks: hidden ones are left out, so strategies and exports skip them too.
    pub fn tracks(&self) -> impl Iterator<Item = (&String, &TrackMeta)> {
        self.tracks
            .iter()
            .filter(|(p, _)| !self.hidden.contains(*p))
    }

    /// Every known track, hidden ones included (for the "Show hidden" view).
    pub fn all_tracks(&self) -> impl Iterator<Item = (&String, &TrackMeta)> {
        self.tracks.iter()
    }

    pub fn is_hidden(&self, path: &str) -> bool {
        self.hidden.contains(path)
    }

    pub fn markers(&self, path: &str) -> &[Marker] {
        self.markers.get(path).map_or(&[], Vec::as_slice)
    }

    pub fn grid(&self, path: &str) -> Option<&Grid> {
        self.grids.get(path)
    }

    pub fn key(&self, path: &str) -> Option<&str> {
        self.keys.get(path).map(String::as_str)
    }

    pub fn genre(&self, path: &str) -> Option<(&str, f32)> {
        self.genres.get(path).map(|(g, c)| (g.as_str(), *c))
    }

    pub fn energy(&self, path: &str) -> Option<u8> {
        self.energies.get(path).copied()
    }

    pub fn waveform(&self, path: &str) -> Option<&[i8]> {
        self.waveforms.get(path).map(Vec::as_slice)
    }

    pub fn playlists(&self) -> &[(String, Vec<String>)] {
        &self.playlists
    }

    /// The path of a track with this stable id.
    pub fn path_of(&self, id: u32) -> Option<&String> {
        self.ids.get(&id)
    }

    /// A different known track whose id equals `path`'s, if any.
    pub fn id_clash(&self, path: &str) -> Option<&String> {
        self.path_of(track_id(path)).filter(|p| *p != path)
    }

    pub fn len(&self) -> usize {
        self.tracks().count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(path: &str, ms: u64) -> Event {
        Event::TrackDiscovered {
            path: path.into(),
            meta: TrackMeta {
                title: None,
                artist: None,
                duration_ms: ms,
            },
        }
    }

    #[test]
    fn first_discovery_wins() {
        let lib = Library::from_events(&[found("a", 1), found("a", 2), found("b", 3)]);
        assert_eq!(lib.len(), 2);
        assert_eq!(lib.tracks().next().unwrap().1.duration_ms, 1);
    }

    #[test]
    fn id_depends_on_the_path_only() {
        let (ab, ba) = (
            Library::from_events(&[found("a", 1), found("b", 1)]),
            Library::from_events(&[found("b", 1), found("a", 1)]),
        );
        assert_eq!(track_id("a"), track_id("a"));
        assert_ne!(track_id("a"), track_id("b"));
        assert_eq!(ab.path_of(track_id("b")), ba.path_of(track_id("b")));
        assert_eq!(ab.id_clash("a"), None);
    }

    #[test]
    fn a_different_path_with_the_same_id_is_reported_as_a_clash() {
        // Birthday search: 31 bits clash within a few tens of thousands of paths.
        let mut seen = std::collections::HashMap::new();
        let (first, second) = (0..)
            .map(|i| format!("track-{i}"))
            .find_map(|p| {
                seen.insert(track_id(&p), p.clone())
                    .map(|earlier| (earlier, p))
            })
            .unwrap();
        let lib = Library::from_events(&[found(&first, 1)]);
        assert_eq!(lib.id_clash(&second), Some(&first));
        assert_eq!(lib.id_clash(&first), None);
    }

    #[test]
    fn hidden_tracks_are_excluded_until_unhidden() {
        let hide = |p: &str| Event::TrackHidden { path: p.into() };
        let mut lib = Library::from_events(&[found("a", 1), found("b", 1), hide("a")]);
        assert_eq!(
            lib.tracks().map(|(p, _)| p.as_str()).collect::<Vec<_>>(),
            ["b"]
        );
        assert_eq!(lib.all_tracks().count(), 2);
        assert!(lib.is_hidden("a") && lib.contains("a"));
        lib.apply(&Event::TrackUnhidden { path: "a".into() });
        assert_eq!(lib.len(), 2);
    }

    #[test]
    fn deleting_a_track_forgets_it_and_its_playlist_entries() {
        let mut lib = Library::from_events(&[
            found("a", 1),
            found("b", 1),
            Event::PlaylistCreated { name: "P".into() },
            Event::PlaylistTracksAdded {
                name: "P".into(),
                paths: vec!["a".into(), "b".into()],
            },
            Event::TrackDeleted { path: "a".into() },
        ]);
        assert!(!lib.contains("a") && lib.path_of(track_id("a")).is_none());
        assert_eq!(lib.playlists()[0].1, ["b"]);
        lib.apply(&found("a", 2)); // a restored file can be found again
        assert!(lib.contains("a"));
    }
}
