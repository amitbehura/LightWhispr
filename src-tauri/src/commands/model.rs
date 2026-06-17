use futures_util::StreamExt;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::io::Write;
use tauri::{AppHandle, Emitter};

use crate::whisper::models::{self, WhisperModel};

#[derive(Clone, Serialize)]
struct DownloadProgress {
    model: String,
    percent: f32,
    bytes_downloaded: u64,
    total_bytes: u64,
}

#[tauri::command]
pub fn is_model_downloaded(model: String) -> Result<bool, String> {
    let model = WhisperModel::from_name(&model).ok_or("unknown model")?;
    Ok(models::is_model_downloaded(model))
}

#[tauri::command]
pub async fn download_model(app: AppHandle, model: String) -> Result<(), String> {
    let model = WhisperModel::from_name(&model).ok_or("unknown model")?;
    let dir = models::model_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

    let final_path = models::model_path(model);
    let tmp_path = dir.join(format!("{}.part", model.filename()));

    let result = download_and_verify(&app, model, &tmp_path).await;

    if result.is_err() {
        let _ = std::fs::remove_file(&tmp_path);
        return result;
    }

    if let Err(e) = std::fs::rename(&tmp_path, &final_path) {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(e.to_string());
    }

    Ok(())
}

async fn download_and_verify(
    app: &AppHandle,
    model: WhisperModel,
    tmp_path: &std::path::Path,
) -> Result<(), String> {
    let response = reqwest::get(model.download_url())
        .await
        .map_err(|e| e.to_string())?;
    let total_bytes = response
        .content_length()
        .unwrap_or(model.approx_size_bytes());

    let mut file = std::fs::File::create(tmp_path).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut downloaded: u64 = 0;
    let mut stream = response.bytes_stream();

    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| e.to_string())?;
        file.write_all(&chunk).map_err(|e| e.to_string())?;
        hasher.update(&chunk);
        downloaded += chunk.len() as u64;

        let _ = app.emit(
            "model-download-progress",
            DownloadProgress {
                model: model.name().to_string(),
                percent: (downloaded as f32 / total_bytes as f32) * 100.0,
                bytes_downloaded: downloaded,
                total_bytes,
            },
        );
    }

    drop(file);

    let hash = format!("{:x}", hasher.finalize());
    if hash != model.expected_sha256() {
        return Err(format!(
            "checksum mismatch for {}: expected {}, got {}",
            model.name(),
            model.expected_sha256(),
            hash
        ));
    }

    Ok(())
}
