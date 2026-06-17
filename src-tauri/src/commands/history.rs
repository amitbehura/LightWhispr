use crate::history::store::{self, HistoryEntry};

#[tauri::command]
pub fn get_history() -> Result<Vec<HistoryEntry>, String> {
    Ok(store::get_all().entries)
}

#[tauri::command]
pub fn delete_history_entry(id: String) -> Result<(), String> {
    store::delete_entry(&id)
}

#[tauri::command]
pub fn clear_history() -> Result<(), String> {
    store::clear()
}

#[tauri::command]
pub fn copy_history_entry(id: String) -> Result<(), String> {
    let history = store::get_all();
    let entry = history
        .entries
        .iter()
        .find(|e| e.id == id)
        .ok_or("entry not found")?;
    let mut clipboard = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    clipboard.set_text(&entry.text).map_err(|e| e.to_string())?;
    Ok(())
}
