//! Folder watching with notify: tells the caller when audio files appear, change or vanish.
use crate::is_audio;
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;

/// Stops watching when dropped.
pub struct FolderWatch(#[allow(dead_code)] RecommendedWatcher);

/// Create, modify and remove of an audio file count; reads and other files do not.
fn is_audio_change(event: &Event) -> bool {
    matches!(
        event.kind,
        EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)
    ) && event.paths.iter().any(|p| is_audio(p))
}

/// Calls `on_change` from a watcher thread for every relevant change under `dir`.
pub fn watch_folder(
    dir: &Path,
    on_change: impl Fn() + Send + 'static,
) -> Result<FolderWatch, String> {
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<Event>| {
        if event.is_ok_and(|e| is_audio_change(&e)) {
            on_change();
        }
    })
    .map_err(|e| e.to_string())?;
    watcher
        .watch(dir, RecursiveMode::Recursive)
        .map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(FolderWatch(watcher))
}

#[cfg(test)]
mod tests {
    use super::*;
    use notify::event::{AccessKind, CreateKind, RemoveKind};

    fn event(kind: EventKind, path: &str) -> Event {
        Event::new(kind).add_path(path.into())
    }

    #[test]
    fn audio_create_and_remove_are_changes() {
        assert!(is_audio_change(&event(
            EventKind::Create(CreateKind::File),
            "a/x.MP3"
        )));
        assert!(is_audio_change(&event(
            EventKind::Remove(RemoveKind::File),
            "a/x.flac"
        )));
    }

    #[test]
    fn other_files_and_reads_are_ignored() {
        assert!(!is_audio_change(&event(
            EventKind::Create(CreateKind::File),
            "a/cover.jpg"
        )));
        assert!(!is_audio_change(&event(
            EventKind::Access(AccessKind::Any),
            "a/x.mp3"
        )));
    }
}
