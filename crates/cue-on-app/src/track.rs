//! Track actions: hide from CueOn, or move the audio file to the trash (ADR-0017).
use crate::{EventStore, Trash, append_event, load_library};
use cue_on_domain::library::Event;
use std::path::Path;

/// Fails unless every path is a track CueOn knows; nothing is touched otherwise.
fn known(store: &dyn EventStore, paths: &[String]) -> Result<(), String> {
    let library = load_library(store)?;
    match paths.iter().find(|p| !library.contains(p)) {
        Some(p) => Err(format!("{p} is not in the library")),
        None => Ok(()),
    }
}

/// Hides or unhides tracks. The files stay on disk and in DJ software.
pub fn set_hidden(
    store: &mut dyn EventStore,
    paths: &[String],
    hidden: bool,
) -> Result<(), String> {
    known(store, paths)?;
    for path in paths {
        let path = path.clone();
        append_event(
            store,
            &if hidden {
                Event::TrackHidden { path }
            } else {
                Event::TrackUnhidden { path }
            },
        )?;
    }
    Ok(())
}

/// Moves each track's file to the system trash, then forgets the track. Only library
/// tracks qualify, so no other path can be trashed; a file already gone is just forgotten.
pub fn delete_tracks(
    store: &mut dyn EventStore,
    trash: &dyn Trash,
    paths: &[String],
) -> Result<(), String> {
    known(store, paths)?;
    for path in paths {
        if trash.exists(Path::new(path)) {
            trash.trash(Path::new(path))?;
        }
        append_event(store, &Event::TrackDeleted { path: path.clone() })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::{MemStore, MemTrash};
    use cue_on_domain::library::TrackMeta;

    fn store() -> MemStore {
        MemStore(
            ["a", "b"]
                .map(|p| Event::TrackDiscovered {
                    path: p.into(),
                    meta: TrackMeta {
                        title: None,
                        artist: None,
                        duration_ms: 1,
                    },
                })
                .to_vec(),
        )
    }

    #[test]
    fn hide_excludes_and_unhide_restores() {
        let mut s = store();
        set_hidden(&mut s, &["a".into()], true).unwrap();
        assert_eq!(load_library(&s).unwrap().len(), 1);
        set_hidden(&mut s, &["a".into()], false).unwrap();
        assert_eq!(load_library(&s).unwrap().len(), 2);
    }

    #[test]
    fn delete_trashes_the_file_and_forgets_the_track() {
        let (mut s, bin) = (store(), MemTrash::default());
        bin.present.borrow_mut().push("a".into());
        delete_tracks(&mut s, &bin, &["a".into()]).unwrap();
        assert_eq!(*bin.trashed.borrow(), [Path::new("a")]);
        assert!(!load_library(&s).unwrap().contains("a"));
    }

    #[test]
    fn delete_refuses_a_path_outside_the_library_and_touches_nothing() {
        let (mut s, bin) = (store(), MemTrash::default());
        bin.present
            .borrow_mut()
            .extend(["a".into(), "C:/Windows/x.dll".into()]);
        let e = delete_tracks(&mut s, &bin, &["a".into(), "C:/Windows/x.dll".into()]).unwrap_err();
        assert!(e.contains("not in the library"), "{e}");
        assert!(bin.trashed.borrow().is_empty());
        assert!(load_library(&s).unwrap().contains("a"));
    }
}
