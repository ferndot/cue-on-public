//! Tauri command wrappers: lock the store, build the safe writer, delegate to `ops`.
use crate::dto::{ApplyDto, ExportDto, PlaylistDto, ScanDto, TrackDetailDto};
use crate::library::{self, LibraryPage, LibraryQuery};
use crate::ops;
use cue_on_app::{
    FixedProbe, RunningAppProbe, SafeWriter, load_library,
};
use cue_on_fs::{
    BeatThisAnalyzer, DspAnalyzer, FolderWatch, FsScanner, StdFs, SystemTrash, TagFirst, watch_folder,
};
use cue_on_process::SysinfoProbe;
use cue_on_store_sqlite::SqliteStore;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::image::Image;
use tauri::{AppHandle, Emitter, Manager, State};

pub struct AppState {
    store: Mutex<SqliteStore>,
    /// Holds the database and the `backups` folder.
    data_dir: PathBuf,
    /// One watcher per source folder; dropping an entry stops it.
    watches: Mutex<HashMap<String, FolderWatch>>,
    queue: Mutex<AnalysisQueue>,
}

impl AppState {
    pub fn open(data_dir: PathBuf) -> Result<Self, String> {
        std::fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;
        let store = SqliteStore::open(&data_dir.join("cue-on.db"))?;
        Ok(Self {
            store: Mutex::new(store),
            data_dir,
            watches: Mutex::default(),
            queue: Mutex::new(AnalysisQueue::default()),
        })
    }

    fn write<T>(
        &self,
        f: impl FnOnce(&mut SqliteStore, &SafeWriter) -> Result<T, String>,
    ) -> Result<T, String> {
        let probe = probe();
        let writer = SafeWriter {
            files: &StdFs,
            probe: probe.as_ref(),
            backup_root: self.data_dir.join("backups"),
            stamp: stamp(),
        };
        f(&mut *self.lock()?, &writer)
    }

    pub(crate) fn lock(&self) -> Result<std::sync::MutexGuard<'_, SqliteStore>, String> {
        self.store
            .lock()
            .map_err(|_| "library store is poisoned".into())
    }
}

/// E2E tests set `CUE_ON_TEST_RUNNING_APPS` (possibly empty) so they never read the process list.
fn probe() -> Box<dyn RunningAppProbe> {
    match std::env::var("CUE_ON_TEST_RUNNING_APPS") {
        Ok(apps) => Box::new(FixedProbe(
            apps.split(',')
                .map(str::trim)
                .filter(|a| !a.is_empty())
                .map(str::to_string)
                .collect(),
        )),
        Err(_) => Box::new(SysinfoProbe),
    }
}

/// Backup folder name; nanoseconds keep two writes in one second apart.
fn stamp() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    format!("{}-{:09}", now.as_secs(), now.subsec_nanos())
}

#[tauri::command]
pub fn list_library(state: State<AppState>, query: LibraryQuery) -> Result<LibraryPage, String> {
    library::list_library(&*state.lock()?, &query)
}

#[tauri::command]
pub fn list_strategies() -> Vec<String> {
    ops::strategies()
}

#[tauri::command]
pub fn preview_apply(
    state: State<AppState>,
    strategy: String,
    paths: Option<Vec<String>>,
) -> Result<ApplyDto, String> {
    ops::preview_apply(&mut *state.lock()?, &strategy, paths.as_deref())
}

#[tauri::command]
pub fn apply_strategy(
    app: AppHandle,
    state: State<AppState>,
    strategy: String,
    paths: Option<Vec<String>>,
) -> Result<ApplyDto, String> {
    ops::apply(&mut *state.lock()?, &strategy, paths.as_deref(), &mut |path, done, total| {
        let _ = app.emit("autocue-progress", AutoCueProgress { path: path.into(), done, total });
    })
}

#[tauri::command]
pub fn scan_folder(
    app: AppHandle,
    state: State<AppState>,
    folder: String,
) -> Result<ScanDto, String> {
    let scan = ops::scan(&mut *state.lock()?, &FsScanner, folder.as_ref())?;
    // The asset protocol (audio playback) may read only folders the user added.
    let _ = app.asset_protocol_scope().allow_directory(&folder, true);
    enqueue_missing(&app);
    Ok(scan)
}

#[derive(Clone, serde::Serialize)]
struct AnalysisProgress {
    path: String,
    /// "started", "done" or "failed".
    state: &'static str,
    error: Option<String>,
}


/// Where the analysis weights live: `CUE_ON_MODELS` if set, else `<app data>/models`.
fn models_dir(state: &AppState) -> PathBuf {
    std::env::var_os("CUE_ON_MODELS").map_or_else(|| state.data_dir.join("models"), PathBuf::from)
}

/// Names of the analysis weight files still to download (empty once all are present).
#[tauri::command]
pub fn missing_weights(state: State<AppState>) -> Vec<&'static str> {
    cue_on_fs::missing_weights(&models_dir(&state))
}

#[derive(Clone, serde::Serialize)]
struct WeightProgress {
    file: &'static str,
    received: u64,
    total: Option<u64>,
}

/// Downloads the missing weights on a background thread, emitting `weights-progress`, then
/// `weights-failed` (with the reason) or `weights-ready`. Analysis starts once they are ready.
#[tauri::command]
pub fn download_weights(app: AppHandle) {
    std::thread::spawn(move || {
        let state = app.state::<AppState>();
        let dir = models_dir(&state);
        for name in cue_on_fs::missing_weights(&dir) {
            let Some(weight) = cue_on_fs::WEIGHTS.iter().find(|w| w.name == name) else {
                continue;
            };
            let result = cue_on_fs::download_weight(&dir, weight, &mut |received, total| {
                let _ = app.emit("weights-progress", WeightProgress { file: weight.name, received, total });
            });
            if let Err(e) = result {
                let _ = app.emit("weights-failed", e);
                return;
            }
        }
        let _ = app.emit("weights-ready", ());
        enqueue_missing(&app);
    });
}

/// Analysis work waiting to run. Tracks queue up as they are found or re-analysed and run one batch
/// at a time; `total` counts the tracks queued since the queue was last idle.
#[derive(Default)]
pub struct AnalysisQueue {
    pending: Vec<String>,
    /// Tracks waiting or being analysed; each path appears once.
    queued: std::collections::HashSet<String>,
    redo: std::collections::HashSet<String>,
    running: bool,
    done: usize,
    total: usize,
}

#[derive(Clone, serde::Serialize)]
struct QueueProgress {
    running: bool,
    done: usize,
    total: usize,
}

fn emit_queue(app: &AppHandle, q: &AnalysisQueue) {
    let _ = app.emit("analysis-queue", QueueProgress { running: q.running, done: q.done, total: q.total });
}

fn emit_track(app: &AppHandle, path: &str, state: &'static str, error: Option<String>) {
    let _ = app.emit("analysis-progress", AnalysisProgress { path: path.into(), state, error });
}

/// Adds tracks to the analysis queue, starting the worker if it is idle. `redo` tracks are analysed
/// again even when they already have results.
fn enqueue(app: &AppHandle, paths: Vec<String>, redo: bool) {
    let state = app.state::<AppState>();
    let Ok(mut q) = state.queue.lock() else { return };
    if !q.running {
        q.done = 0;
        q.total = 0;
    }
    let mut added = 0;
    for p in paths {
        if q.queued.contains(&p) {
            // Already waiting: a redo request upgrades it; a running track keeps the run it has.
            if redo && q.pending.contains(&p) {
                q.redo.insert(p);
            }
            continue;
        }
        if redo {
            q.redo.insert(p.clone());
        }
        q.queued.insert(p.clone());
        q.pending.push(p);
        added += 1;
    }
    q.total += added;
    if added == 0 && !q.running {
        return;
    }
    if !q.running {
        q.running = true;
        let app = app.clone();
        std::thread::spawn(move || run_queue(app));
    }
    emit_queue(app, &q);
}

/// Queues every track that still lacks a grid or a feature result.
fn enqueue_missing(app: &AppHandle) {
    let state = app.state::<AppState>();
    let missing: Vec<String> = match state.lock() {
        Ok(store) => {
            let Ok(library) = cue_on_app::load_library(&*store) else { return };
            library
                .tracks()
                .map(|(p, _)| p.clone())
                .filter(|p| cue_on_app::needs_grid(&library, p, &[]) || cue_on_app::needs_features(&library, p, &[]))
                .collect()
        }
        Err(_) => return,
    };
    enqueue(app, missing, false);
}

/// Worker: takes whatever is pending as one batch, then repeats until the queue is empty.
fn run_queue(app: AppHandle) {
    let models = models_dir(&app.state::<AppState>());
    let grid = BeatThisAnalyzer::new(models.clone());
    let features = TagFirst(DspAnalyzer::new(models));
    loop {
        let (batch, redo) = {
            let state = app.state::<AppState>();
            let Ok(mut q) = state.queue.lock() else { return };
            if q.pending.is_empty() {
                q.running = false;
                emit_queue(&app, &q);
                return;
            }
            let redo: Vec<String> = std::mem::take(&mut q.redo).into_iter().collect();
            (std::mem::take(&mut q.pending), redo)
        };
        let state = app.state::<AppState>();
        let library = match state.lock().and_then(|store| cue_on_app::load_library(&*store)) {
            Ok(library) => library,
            Err(e) => {
                for path in &batch {
                    emit_track(&app, path, "failed", Some(e.clone()));
                }
                continue;
            }
        };
        for path in batch {
            emit_track(&app, &path, "started", None);
            let mut errors = Vec::new();
            if cue_on_app::needs_grid(&library, &path, &redo) {
                if let Err(e) = cue_on_app::analyze_grid(&state.store, &grid, &path) {
                    errors.push(e);
                }
            }
            if cue_on_app::needs_features(&library, &path, &redo) {
                if let Err(e) = cue_on_app::analyze_features_one(&state.store, &features, &library, &path, &redo) {
                    errors.push(e);
                }
            }
            let result = if errors.is_empty() { ("done", None) } else { ("failed", Some(errors.join("; "))) };
            emit_track(&app, &path, result.0, result.1);
            if let Ok(mut q) = state.queue.lock() {
                q.queued.remove(&path);
                q.done += 1;
                emit_queue(&app, &q);
            }
        }
    }
}

/// Re-queues the given tracks, analysing them again even when they already have results.
#[tauri::command]
pub fn reanalyse_tracks(app: AppHandle, paths: Vec<String>) {
    enqueue(&app, paths.clone(), true);
}

#[tauri::command]
pub fn export_rekordbox_xml(state: State<AppState>, path: String) -> Result<ExportDto, String> {
    state.write(|store, w| ops::export_rekordbox_xml(store, w, path.as_ref()))
}

#[tauri::command]
pub fn undo_last_write(state: State<AppState>) -> Result<String, String> {
    state.write(|store, w| ops::undo(store, w))
}

#[tauri::command]
pub fn list_playlists(state: State<AppState>) -> Result<Vec<PlaylistDto>, String> {
    ops::playlists(&*state.lock()?)
}

#[tauri::command]
pub fn create_playlist(state: State<AppState>, name: String) -> Result<(), String> {
    ops::create_playlist(&mut *state.lock()?, &name)
}

#[tauri::command]
pub fn delete_playlist(state: State<AppState>, name: String) -> Result<(), String> {
    ops::delete_playlist(&mut *state.lock()?, &name)
}

#[tauri::command]
pub fn add_to_playlist(
    state: State<AppState>,
    name: String,
    paths: Vec<String>,
) -> Result<(), String> {
    ops::add_to_playlist(&mut *state.lock()?, &name, &paths)
}

#[tauri::command]
pub fn hide_tracks(state: State<AppState>, paths: Vec<String>, hidden: bool) -> Result<(), String> {
    ops::set_hidden(&mut *state.lock()?, &paths, hidden)
}

/// Moves the files to the system trash and forgets the tracks (ADR-0016).
#[tauri::command]
pub fn delete_tracks(state: State<AppState>, paths: Vec<String>) -> Result<(), String> {
    ops::delete_tracks(&mut *state.lock()?, &SystemTrash, &paths)
}

/// Min/max peaks of the track, interleaved and scaled to -127..=127; empty until analysed.
#[tauri::command]
pub fn track_waveform(state: State<AppState>, path: String) -> Result<Vec<i8>, String> {
    let library = load_library(&*state.lock()?)?;
    Ok(library
        .waveform(&path)
        .map(<[i8]>::to_vec)
        .unwrap_or_default())
}

#[tauri::command]
pub fn get_track(state: State<AppState>, path: String) -> Result<TrackDetailDto, String> {
    ops::track(&*state.lock()?, &path)
}

/// Sets the taskbar icon. The frontend draws it, so it follows the theme.
#[tauri::command]
pub fn set_window_icon(
    app: AppHandle,
    rgba: Vec<u8>,
    width: u32,
    height: u32,
) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or("main window missing")?;
    window
        .set_icon(Image::new_owned(rgba, width, height))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn export_playlists_rekordbox_xml(
    state: State<AppState>,
    path: String,
    names: Vec<String>,
) -> Result<ExportDto, String> {
    state.write(|store, w| ops::export_playlists_rekordbox_xml(store, w, path.as_ref(), &names))
}

#[tauri::command]
pub fn export_tracks_rekordbox_xml(
    state: State<AppState>,
    path: String,
    paths: Vec<String>,
) -> Result<ExportDto, String> {
    state.write(|store, w| ops::export_tracks_rekordbox_xml(store, w, path.as_ref(), &paths))
}

/// Emits `folder-changed` with the folder path whenever audio files in it change.
#[tauri::command]
pub fn watch_folder_changes(
    app: AppHandle,
    state: State<AppState>,
    folder: String,
) -> Result<(), String> {
    let emitted = folder.clone();
    let watch = watch_folder(folder.as_ref(), move || {
        let _ = app.emit("folder-changed", &emitted);
    })?;
    state
        .watches
        .lock()
        .map_err(|_| "watch list is poisoned".to_string())?
        .insert(folder, watch);
    Ok(())
}

#[tauri::command]
pub fn unwatch_folder(state: State<AppState>, folder: String) -> Result<(), String> {
    state
        .watches
        .lock()
        .map_err(|_| "watch list is poisoned".to_string())?
        .remove(&folder);
    Ok(())
}

#[derive(Clone, serde::Serialize)]
struct AutoCueProgress {
    path: String,
    done: usize,
    total: usize,
}
