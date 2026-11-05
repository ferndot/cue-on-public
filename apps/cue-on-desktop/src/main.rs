#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use cue_on_desktop::commands::{self, AppState};
use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let state = AppState::open(app.path().app_data_dir()?)?;
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_library,
            commands::missing_weights,
            commands::download_weights,
            commands::reanalyse_tracks,
            commands::list_strategies,
            commands::preview_apply,
            commands::apply_strategy,
            commands::scan_folder,
            commands::watch_folder_changes,
            commands::unwatch_folder,
            commands::export_rekordbox_xml,
            commands::export_playlists_rekordbox_xml,
            commands::export_tracks_rekordbox_xml,
            commands::undo_last_write,
            commands::list_playlists,
            commands::create_playlist,
            commands::add_to_playlist,
            cue_on_desktop::ui_commands::remove_from_playlist,
            commands::delete_playlist,
            commands::get_track,
            commands::track_waveform,
            commands::hide_tracks,
            commands::delete_tracks,
            commands::set_window_icon,
        ])
        .run(tauri::generate_context!())
        .expect("failed to run CueOn");
}
