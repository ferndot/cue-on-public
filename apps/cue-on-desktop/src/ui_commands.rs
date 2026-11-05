//! Small UI-only commands that do not belong to the library module.
use crate::commands::AppState;
use tauri::State;

#[tauri::command]
pub fn remove_from_playlist(
    state: State<AppState>,
    name: String,
    paths: Vec<String>,
) -> Result<(), String> {
    cue_on_app::remove_from_playlist(&mut *state.lock()?, &name, &paths)
}
