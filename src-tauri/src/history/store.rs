use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;

use crate::whisper::models;

const MAX_ENTRIES: usize = 500;

static FILE_LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: String,
    pub text: String,
    pub timestamp: String,
    pub duration_secs: f32,
    pub model: String,
    pub language: String,
}

impl HistoryEntry {
    pub fn new(text: String, duration_secs: f32, model: String, language: String) -> Self {
        let now = Utc::now();
        Self {
            id: now.timestamp_millis().to_string(),
            text,
            timestamp: now.to_rfc3339(),
            duration_secs,
            model,
            language,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct History {
    pub entries: Vec<HistoryEntry>,
}

pub fn history_path() -> PathBuf {
    models::data_dir().join("history.json")
}

fn load() -> History {
    let path = history_path();
    if !path.exists() {
        return History::default();
    }
    match std::fs::read_to_string(&path) {
        Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
        Err(_) => History::default(),
    }
}

fn save(history: &History) -> Result<(), String> {
    let path = history_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("tmp");
    let json = serde_json::to_string_pretty(history).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, &json).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&path);
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn get_all() -> History {
    let _lock = FILE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    load()
}

pub fn add_entry(entry: HistoryEntry) -> Result<(), String> {
    let _lock = FILE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut history = load();
    history.entries.insert(0, entry);
    if history.entries.len() > MAX_ENTRIES {
        history.entries.truncate(MAX_ENTRIES);
    }
    save(&history)
}

pub fn delete_entry(id: &str) -> Result<(), String> {
    if !id.chars().all(|c| c.is_ascii_digit()) {
        return Err("invalid history entry ID".into());
    }
    let _lock = FILE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut history = load();
    history.entries.retain(|e| e.id != id);
    save(&history)
}

pub fn clear() -> Result<(), String> {
    let _lock = FILE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    save(&History::default())
}
