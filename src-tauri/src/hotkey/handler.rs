use std::io::Write;
use std::time::Instant;

use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use crate::commands::recording::{do_start_recording, do_stop_recording};
use crate::commands::transcription::do_transcribe;
use crate::history::store::HistoryEntry;
use crate::paste::inserter;
use crate::sound;
use crate::state::AppState;
use crate::whisper::models;

const MAX_LOG_SIZE: u64 = 5_000_000;

fn log(msg: &str) {
    eprintln!("{msg}");
    let path = models::data_dir().join("debug.log");
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if path.metadata().ok().map(|m| m.len() > MAX_LOG_SIZE).unwrap_or(false) {
        let _ = std::fs::remove_file(&path);
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(file, "{msg}");
    }
}

pub fn register(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let hotkey = {
        let state = app.state::<AppState>();
        state
            .settings
            .lock()
            .map(|s| s.hotkey.clone())
            .unwrap_or_else(|_| "F9".to_string())
    };

    register_shortcut(app, &hotkey)?;
    log(&format!("hotkey registered: {hotkey}"));
    Ok(())
}

pub fn re_register(app: &AppHandle, new_hotkey: &str) -> Result<(), String> {
    let _: Shortcut = new_hotkey
        .parse()
        .map_err(|e| format!("invalid hotkey \"{new_hotkey}\": {e}"))?;

    let old_hotkey = {
        let state = app.state::<AppState>();
        state.settings.lock().map(|s| s.hotkey.clone()).unwrap_or_else(|_| "F9".to_string())
    };

    if let Ok(old) = old_hotkey.parse::<Shortcut>() {
        let _ = app.global_shortcut().unregister(old);
    }

    register_shortcut(app, new_hotkey).map_err(|e| {
        let _ = register_shortcut(app, &old_hotkey);
        format!("failed to register \"{new_hotkey}\": {e}")
    })
}

fn register_shortcut(app: &AppHandle, hotkey: &str) -> Result<(), Box<dyn std::error::Error>> {
    let shortcut: Shortcut = hotkey.parse()?;
    let app_handle = app.clone();

    app.global_shortcut()
        .on_shortcut(shortcut, move |_app, _shortcut, event| {
            handle_hotkey(app_handle.clone(), event.state());
        })?;

    Ok(())
}

fn handle_hotkey(app: AppHandle, key_state: ShortcutState) {
    let state = app.state::<AppState>();

    let (recording_mode, sound_enabled) = match state.settings.lock() {
        Ok(s) => (s.recording_mode.clone(), s.sound_enabled),
        Err(_) => ("toggle".to_string(), true),
    };

    let is_recording = match state.is_recording.lock() {
        Ok(guard) => *guard,
        Err(_) => {
            log("failed to lock is_recording");
            return;
        }
    };

    match recording_mode.as_str() {
        "push_to_talk" => match key_state {
            ShortcutState::Pressed if !is_recording => start_recording(&app, &state, sound_enabled),
            ShortcutState::Released if is_recording => stop_and_transcribe(app, sound_enabled),
            _ => {}
        },
        _ => {
            // toggle mode: only act on Pressed
            if key_state != ShortcutState::Pressed {
                return;
            }
            if !is_recording {
                start_recording(&app, &state, sound_enabled);
            } else {
                stop_and_transcribe(app, sound_enabled);
            }
        }
    }
}

fn start_recording(app: &AppHandle, state: &AppState, sound_enabled: bool) {
    match do_start_recording(state) {
        Ok(_) => {
            if let Ok(mut start) = state.recording_start.lock() {
                *start = Some(Instant::now());
            }
            if sound_enabled {
                sound::play_start();
            }
            let _ = app.emit("recording-started", ());
            log("recording started");
        }
        Err(e) => log(&format!("failed to start recording: {e}")),
    }
}

fn stop_and_transcribe(app: AppHandle, sound_enabled: bool) {
    let state = app.state::<AppState>();

    let sample_count = match do_stop_recording(&state) {
        Ok(count) => count,
        Err(e) => {
            log(&format!("failed to stop recording: {e}"));
            return;
        }
    };

    let duration_secs = state
        .recording_start
        .lock()
        .ok()
        .and_then(|mut s| s.take())
        .map(|start| start.elapsed().as_secs_f32())
        .unwrap_or(0.0);

    if sound_enabled {
        sound::play_stop();
    }
    let _ = app.emit("recording-stopped", ());
    log(&format!(
        "recording stopped: {sample_count} samples ({duration_secs:.1}s)"
    ));

    if sample_count == 0 {
        log("no samples captured, skipping transcription");
        return;
    }

    std::thread::spawn(move || {
        let state = app.state::<AppState>();

        let (model, language, cleanup, auto_paste) = match state.settings.lock() {
            Ok(s) => (
                s.model.clone(),
                s.language.clone(),
                s.cleanup_enabled,
                s.auto_paste,
            ),
            Err(_) => ("base".to_string(), "en".to_string(), true, true),
        };

        match do_transcribe(&state, &model, &language, cleanup) {
            Ok(text) if !text.is_empty() => {
                log(&format!("transcribed: \"{text}\""));

                let entry =
                    HistoryEntry::new(text.clone(), duration_secs, model, language);
                if let Err(e) = crate::history::store::add_entry(entry.clone()) {
                    log(&format!("failed to save history: {e}"));
                }
                let _ = app.emit("history-updated", &entry);

                if auto_paste {
                    match inserter::insert_text(&text) {
                        Ok(_) => log("paste succeeded"),
                        Err(e) => log(&format!("failed to paste text: {e}")),
                    }
                } else {
                    if let Ok(mut clipboard) = arboard::Clipboard::new() {
                        let _ = clipboard.set_text(&text);
                        log("copied to clipboard (auto-paste disabled)");
                    }
                }
            }
            Ok(_) => log("transcription returned empty text after cleanup"),
            Err(e) => log(&format!("transcription failed: {e}")),
        }
    });
}
