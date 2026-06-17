use tauri::State;

use crate::cleanup::postprocess;
use crate::state::AppState;
use crate::whisper::{engine, models};

pub fn do_transcribe(state: &AppState, model: &str, language: &str, cleanup: bool) -> Result<String, String> {
    let whisper_model = models::WhisperModel::from_name(model).ok_or("unknown model")?;

    let audio = std::mem::take(
        &mut *state.audio_buffer.lock().map_err(|e| e.to_string())?,
    );

    if audio.is_empty() {
        return Err("no audio recorded".into());
    }

    let mut ctx_guard = state.whisper_context.lock().map_err(|e| e.to_string())?;
    let needs_reload = match &*ctx_guard {
        Some((loaded_model, _)) => loaded_model != model,
        None => true,
    };
    if needs_reload {
        let path = models::model_path(whisper_model);
        let ctx = engine::load_model(&path)?;
        *ctx_guard = Some((model.to_string(), ctx));
    }

    let (_, ctx) = ctx_guard.as_ref().ok_or("model not loaded")?;
    let raw_text = engine::transcribe(ctx, &audio, language)?;

    if cleanup {
        Ok(postprocess::cleanup(&raw_text))
    } else {
        Ok(raw_text.trim().to_string())
    }
}

#[tauri::command]
pub async fn transcribe_audio(
    state: State<'_, AppState>,
    model: String,
    language: Option<String>,
) -> Result<String, String> {
    let language = language.unwrap_or_else(|| "en".to_string());
    let cleanup = state.settings.lock().map(|s| s.cleanup_enabled).unwrap_or(true);
    do_transcribe(&state, &model, &language, cleanup)
}
