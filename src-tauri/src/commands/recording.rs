use tauri::State;

use crate::audio::capture;
use crate::state::AppState;

pub fn do_start_recording(state: &AppState) -> Result<(), String> {
    let mut handle_guard = state.capture_handle.lock().map_err(|e| e.to_string())?;
    if handle_guard.is_some() {
        return Err("already recording".into());
    }

    let handle = capture::start_capture()?;
    *handle_guard = Some(handle);
    *state.is_recording.lock().map_err(|e| e.to_string())? = true;

    Ok(())
}

pub fn do_stop_recording(state: &AppState) -> Result<usize, String> {
    let handle = {
        let mut guard = state.capture_handle.lock().map_err(|e| e.to_string())?;
        guard.take()
    };

    let Some(handle) = handle else {
        return Err("not recording".into());
    };

    let samples = handle.stop();
    let count = samples.len();

    *state.audio_buffer.lock().map_err(|e| e.to_string())? = samples;
    *state.is_recording.lock().map_err(|e| e.to_string())? = false;

    Ok(count)
}

#[tauri::command]
pub fn start_recording(state: State<AppState>) -> Result<(), String> {
    do_start_recording(&state)
}

#[tauri::command]
pub fn stop_recording(state: State<AppState>) -> Result<usize, String> {
    do_stop_recording(&state)
}
