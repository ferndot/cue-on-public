//! Playlist use cases: named, ordered track lists kept as events (ADR-0007).
use crate::{EventStore, append_event, load_library};
use cue_on_domain::library::Event;

pub fn create_playlist(store: &mut dyn EventStore, name: &str) -> Result<(), String> {
    if load_library(store)?
        .playlists()
        .iter()
        .any(|(n, _)| n == name)
    {
        return Err(format!("playlist {name:?} already exists"));
    }
    append_event(store, &Event::PlaylistCreated { name: name.into() })
}

/// Appends tracks by stable TrackID (as shown by `list` and exported); nothing is stored if any id is unknown.
pub fn add_to_playlist(store: &mut dyn EventStore, name: &str, ids: &[u32]) -> Result<(), String> {
    let library = load_library(store)?;
    if !library.playlists().iter().any(|(n, _)| n == name) {
        return Err(format!("no playlist named {name:?}"));
    }
    let paths = ids
        .iter()
        .map(|&id| {
            library
                .path_of(id)
                .cloned()
                .ok_or(format!("no track with id {id}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    append_event(
        store,
        &Event::PlaylistTracksAdded {
            name: name.into(),
            paths,
        },
    )
}

/// Removes a playlist. Its tracks stay in the library.
pub fn delete_playlist(store: &mut dyn EventStore, name: &str) -> Result<(), String> {
    if !load_library(store)?
        .playlists()
        .iter()
        .any(|(n, _)| n == name)
    {
        return Err(format!("no playlist named {name:?}"));
    }
    append_event(store, &Event::PlaylistDeleted { name: name.into() })
}

/// Removes a track (by path) from a playlist; the track stays in the library.
pub fn remove_from_playlist(store: &mut dyn EventStore, name: &str, paths: &[String]) -> Result<(), String> {
    let library = load_library(store)?;
    if !library.playlists().iter().any(|(n, _)| n == name) {
        return Err(format!("no playlist named {name:?}"));
    }
    for path in paths {
        append_event(store, &Event::PlaylistTrackRemoved { name: name.into(), path: path.clone() })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::MemStore;
    use cue_on_domain::library::{TrackMeta, track_id};

    fn store_with(paths: &[&str]) -> MemStore {
        MemStore(
            paths
                .iter()
                .map(|p| Event::TrackDiscovered {
                    path: (*p).into(),
                    meta: TrackMeta {
                        title: None,
                        artist: None,
                        duration_ms: 1,
                    },
                })
                .collect(),
        )
    }

    #[test]
    fn adds_in_order_and_rejects_unknown_id_atomically() {
        let mut s = store_with(&["a", "b", "c"]);
        create_playlist(&mut s, "P").unwrap();
        assert!(create_playlist(&mut s, "P").is_err());
        let (a, c) = (track_id("a"), track_id("c"));
        let e = add_to_playlist(&mut s, "P", &[c, 9]).unwrap_err();
        assert!(e.contains('9'), "{e}");
        add_to_playlist(&mut s, "P", &[c, a]).unwrap();
        assert_eq!(load_library(&s).unwrap().playlists()[0].1, ["c", "a"]);
        remove_from_playlist(&mut s, "P", &["c".into()]).unwrap();
        assert_eq!(load_library(&s).unwrap().playlists()[0].1, ["a"]);
    }
}
