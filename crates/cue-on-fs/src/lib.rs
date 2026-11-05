//! Driven adapters over the filesystem: FolderScanner (tags read with lofty) and FileStore.
mod analysis;
mod features;
mod genre;
mod mik;
mod files;
pub use mik::{MikFacts, TagFirst, facts_from_fields, read_mik};
mod watch;
mod weights;
pub use analysis::BeatThisAnalyzer;
use cue_on_app::{FolderScanner, ScanItem};
use cue_on_domain::library::TrackMeta;
pub use features::DspAnalyzer;
pub use files::{StdFs, SystemTrash};
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::tag::Accessor;
use std::path::{Path, PathBuf};
pub use watch::{FolderWatch, watch_folder};
pub use weights::{WEIGHTS, Weight, download as download_weight, missing as missing_weights};

const AUDIO_EXT: &[&str] = &["mp3", "flac", "wav", "aiff", "aif", "m4a", "ogg", "opus"];

pub struct FsScanner;

fn files_under(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    for entry in std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.is_dir() {
            files_under(&path, out)?;
        } else {
            out.push(path);
        }
    }
    Ok(())
}

pub(crate) fn is_audio(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| AUDIO_EXT.contains(&e.to_ascii_lowercase().as_str()))
}

fn read_meta(path: &Path) -> Option<TrackMeta> {
    let file = lofty::read_from_path(path).ok()?;
    let tag = file.primary_tag().or_else(|| file.first_tag());
    Some(TrackMeta {
        title: tag.and_then(|t| t.title().map(|s| s.to_string())),
        artist: tag.and_then(|t| t.artist().map(|s| s.to_string())),
        duration_ms: file.properties().duration().as_millis() as u64,
    })
}

impl FolderScanner for FsScanner {
    fn scan(&self, dir: &Path) -> Result<Vec<ScanItem>, String> {
        let dir = std::path::absolute(dir).map_err(|e| e.to_string())?;
        let mut files = Vec::new();
        files_under(&dir, &mut files)?;
        files.sort();
        Ok(files
            .into_iter()
            .map(|p| {
                let path = track_key(&p);
                match is_audio(&p).then(|| read_meta(&p)).flatten() {
                    Some(meta) => ScanItem::Track { path, meta },
                    None => ScanItem::Skipped { path },
                }
            })
            .collect())
    }
}

/// Track identity: forward slashes on every OS, matching Rekordbox XML `Location` paths.
fn track_key(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_uses_forward_slashes() {
        assert_eq!(track_key(Path::new(r"C:\Music\a.mp3")), "C:/Music/a.mp3");
    }
}
