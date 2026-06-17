use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::whisper::models;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub model: String,
    pub language: String,
    pub cleanup_enabled: bool,
    pub auto_paste: bool,
    pub hotkey: String,
    #[serde(default = "default_true")]
    pub sound_enabled: bool,
    #[serde(default = "default_recording_mode")]
    pub recording_mode: String,
    #[serde(default)]
    pub auto_start: bool,
}

fn default_true() -> bool {
    true
}

fn default_recording_mode() -> String {
    "toggle".to_string()
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            model: "base".to_string(),
            language: "en".to_string(),
            cleanup_enabled: true,
            auto_paste: true,
            hotkey: "F9".to_string(),
            sound_enabled: true,
            recording_mode: "toggle".to_string(),
            auto_start: false,
        }
    }
}

pub fn settings_path() -> PathBuf {
    models::data_dir().join("settings.json")
}

pub fn load() -> AppSettings {
    let path = settings_path();
    if !path.exists() {
        return AppSettings::default();
    }
    match std::fs::read_to_string(&path) {
        Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
        Err(_) => AppSettings::default(),
    }
}

pub fn save(settings: &AppSettings) -> Result<(), String> {
    let path = settings_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("tmp");
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, &json).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&path);
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    Ok(())
}
