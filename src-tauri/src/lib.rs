mod audio;
mod cleanup;
mod commands;
mod history;
mod hotkey;
mod paste;
mod settings;
mod sound;
mod state;
mod tray;
mod whisper;

use state::AppState;
use tauri::Manager;
use tauri_plugin_autostart::MacosLauncher;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            commands::recording::start_recording,
            commands::recording::stop_recording,
            commands::model::is_model_downloaded,
            commands::model::download_model,
            commands::transcription::transcribe_audio,
            commands::history::get_history,
            commands::history::delete_history_entry,
            commands::history::clear_history,
            commands::history::copy_history_entry,
            commands::settings::get_settings,
            commands::settings::update_settings,
            commands::settings::update_hotkey,
            commands::settings::set_autostart,
            commands::settings::get_autostart
        ])
        .setup(|app| {
            tray::setup_tray(app.handle())?;
            if let Err(e) = hotkey::handler::register(app.handle()) {
                eprintln!("failed to register global hotkey: {e}");
            }
            if let Some(window) = app.get_webview_window("main") {
                window.hide()?;
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                window.hide().ok();
                api.prevent_close();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
