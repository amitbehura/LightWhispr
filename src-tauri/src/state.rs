use std::sync::Mutex;
use std::time::Instant;
use whisper_rs::WhisperContext;

use crate::audio::capture::CaptureHandle;
use crate::settings::store::AppSettings;

pub struct AppState {
    pub is_recording: Mutex<bool>,
    pub capture_handle: Mutex<Option<CaptureHandle>>,
    pub audio_buffer: Mutex<Vec<f32>>,
    pub whisper_context: Mutex<Option<(String, WhisperContext)>>,
    pub settings: Mutex<AppSettings>,
    pub recording_start: Mutex<Option<Instant>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            is_recording: Mutex::new(false),
            capture_handle: Mutex::new(None),
            audio_buffer: Mutex::new(Vec::new()),
            whisper_context: Mutex::new(None),
            settings: Mutex::new(crate::settings::store::load()),
            recording_start: Mutex::new(None),
        }
    }
}
