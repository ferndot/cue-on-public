//! One function per command, over ports, so tests run on in-memory adapters.
use crate::dto::{ApplyDto, ExportDto, MarkerDto, PlaylistDto, ScanDto, TrackDetailDto};
use cue_on_app::{
    EventStore, FolderScanner, SafeWriter, export_markers, load_library,
    scan_folder, undo_last_write,
};
use cue_on_domain::library::track_id;
use cue_on_rekordbox_xml::RekordboxXml;
use cue_on_strategy::{builtin, builtin_names};
use std::path::Path;

pub fn strategies() -> Vec<String> {
    builtin_names().map(String::from).collect()
}

fn run_strategy(
    store: &mut dyn EventStore,
    name: &str,
    dry_run: bool,
    only: Option<&[String]>,
    on_track: &mut dyn FnMut(&str, usize, usize),
) -> Result<ApplyDto, String> {
    let strategy = builtin(name).ok_or_else(|| {
        format!(
            "unknown strategy {name:?}; built-in: {}",
            strategies().join(", ")
        )
    })??;
    Ok(cue_on_app::apply_strategy_with_progress(store, &strategy, dry_run, only, on_track)?.into())
}

/// `only`: track paths to plan; `None` means the whole library.
pub fn preview_apply(
    store: &mut dyn EventStore,
    name: &str,
    only: Option<&[String]>,
) -> Result<ApplyDto, String> {
    run_strategy(store, name, true, only, &mut |_, _, _| {})
}

pub fn apply(
    store: &mut dyn EventStore,
    name: &str,
    only: Option<&[String]>,
    on_track: &mut dyn FnMut(&str, usize, usize),
) -> Result<ApplyDto, String> {
    run_strategy(store, name, false, only, on_track)
}

pub fn scan(
    store: &mut dyn EventStore,
    scanner: &dyn FolderScanner,
    dir: &Path,
) -> Result<ScanDto, String> {
    Ok(scan_folder(store, scanner, dir)?.into())
}

pub fn export_rekordbox_xml(
    store: &mut dyn EventStore,
    writer: &SafeWriter,
    file: &Path,
) -> Result<ExportDto, String> {
    Ok(export_markers(store, &RekordboxXml, writer, file)?.into())
}

/// Returns the restored file's path.
pub fn undo(store: &mut dyn EventStore, writer: &SafeWriter) -> Result<String, String> {
    Ok(undo_last_write(store, writer)?
        .to_string_lossy()
        .into_owned())
}

pub fn playlists(store: &dyn EventStore) -> Result<Vec<PlaylistDto>, String> {
    let library = load_library(store)?;
    Ok(library
        .playlists()
        .iter()
        .map(|(name, paths)| PlaylistDto {
            name: name.clone(),
            tracks: paths.iter().filter(|p| !library.is_hidden(p)).count(),
        })
        .collect())
}

pub fn create_playlist(store: &mut dyn EventStore, name: &str) -> Result<(), String> {
    cue_on_app::create_playlist(store, name)
}

/// Adds tracks by path; a path the library does not know is an error.
pub fn add_to_playlist(
    store: &mut dyn EventStore,
    name: &str,
    paths: &[String],
) -> Result<(), String> {
    let ids: Vec<u32> = paths.iter().map(|p| track_id(p)).collect();
    cue_on_app::add_to_playlist(store, name, &ids)
}

pub fn track(store: &dyn EventStore, path: &str) -> Result<TrackDetailDto, String> {
    let library = load_library(store)?;
    let (_, meta) = library
        .tracks()
        .find(|(p, _)| p.as_str() == path)
        .ok_or_else(|| format!("no track at {path:?}"))?;
    let markers = library
        .markers(path)
        .iter()
        .map(|m| MarkerDto {
            kind: m.kind.as_str().into(),
            slot: m.slot,
            start_micros: m.start.micros,
            end_micros: m.end.as_ref().map(|e| e.micros),
            label: m.label.clone(),
        })
        .collect();
    Ok(TrackDetailDto {
        path: path.into(),
        title: meta.title.clone(),
        markers,
    })
}

pub fn delete_playlist(store: &mut dyn EventStore, name: &str) -> Result<(), String> {
    cue_on_app::delete_playlist(store, name)
}

pub fn export_playlists_rekordbox_xml(
    store: &mut dyn EventStore,
    writer: &SafeWriter,
    file: &Path,
    names: &[String],
) -> Result<ExportDto, String> {
    Ok(cue_on_app::export_playlists(store, &RekordboxXml, writer, file, names)?.into())
}

pub fn export_tracks_rekordbox_xml(
    store: &mut dyn EventStore,
    writer: &SafeWriter,
    file: &Path,
    paths: &[String],
) -> Result<ExportDto, String> {
    Ok(cue_on_app::export_tracks(store, &RekordboxXml, writer, file, paths)?.into())
}

pub fn set_hidden(
    store: &mut dyn EventStore,
    paths: &[String],
    hidden: bool,
) -> Result<(), String> {
    cue_on_app::set_hidden(store, paths, hidden)
}

/// Moves the files to the trash and forgets the tracks; paths outside the library are refused.
pub fn delete_tracks(
    store: &mut dyn EventStore,
    trash: &dyn cue_on_app::Trash,
    paths: &[String],
) -> Result<(), String> {
    cue_on_app::delete_tracks(store, trash, paths)
}
