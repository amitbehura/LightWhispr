use std::path::Path;
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

pub fn load_model(path: &Path) -> Result<WhisperContext, String> {
    let path_str = path.to_str().ok_or("invalid model path")?;
    WhisperContext::new_with_params(path_str, WhisperContextParameters::default())
        .map_err(|e| e.to_string())
}

pub fn transcribe(ctx: &WhisperContext, audio: &[f32], language: &str) -> Result<String, String> {
    let mut state = ctx.create_state().map_err(|e| e.to_string())?;

    let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
    params.set_language(Some(language));
    params.set_print_special(false);
    params.set_print_progress(false);
    params.set_print_realtime(false);
    params.set_print_timestamps(false);

    state.full(params, audio).map_err(|e| e.to_string())?;

    let num_segments = state.full_n_segments().map_err(|e| e.to_string())?;
    let mut text = String::new();
    for i in 0..num_segments {
        text.push_str(&state.full_get_segment_text(i).map_err(|e| e.to_string())?);
    }

    Ok(text.trim().to_string())
}
