use serde::Serialize;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, Serialize)]
pub enum WhisperModel {
    Tiny,
    Base,
    Small,
    Medium,
}

impl WhisperModel {
    pub fn name(&self) -> &'static str {
        match self {
            WhisperModel::Tiny => "tiny",
            WhisperModel::Base => "base",
            WhisperModel::Small => "small",
            WhisperModel::Medium => "medium",
        }
    }

    pub fn filename(&self) -> String {
        format!("ggml-{}.bin", self.name())
    }

    pub fn download_url(&self) -> String {
        format!(
            "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-{}.bin",
            self.name()
        )
    }

    pub fn approx_size_bytes(&self) -> u64 {
        match self {
            WhisperModel::Tiny => 75_000_000,
            WhisperModel::Base => 142_000_000,
            WhisperModel::Small => 466_000_000,
            WhisperModel::Medium => 1_500_000_000,
        }
    }

    pub fn expected_sha256(&self) -> &'static str {
        match self {
            WhisperModel::Tiny => "be07e048e1e599ad46341c8d2a135645097a538221678b7acdd1b1919c6e1b21",
            WhisperModel::Base => "60ed5bc3dd14eea856493d334349b405782ddcaf0028d4b5df4088345fba2efe",
            WhisperModel::Small => "1be3a9b2063867b937e64e2ec7483364a79917e157fa98c5d94b5c1571c230d4",
            WhisperModel::Medium => "6c14d5adee5f86394037b4e4e8b59f1673b6cee10e3cf0b11bbdbee79c156208",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "tiny" => Some(WhisperModel::Tiny),
            "base" => Some(WhisperModel::Base),
            "small" => Some(WhisperModel::Small),
            "medium" => Some(WhisperModel::Medium),
            _ => None,
        }
    }
}

pub fn data_dir() -> PathBuf {
    dirs::data_dir().unwrap_or_else(std::env::temp_dir).join("lightwhispr")
}

pub fn model_dir() -> PathBuf {
    let dir = data_dir().join("models");
    if !dir.exists() {
        let _ = std::fs::create_dir_all(data_dir());
        let old = dirs::data_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("snappy-popcorn")
            .join("models");
        if old.exists() {
            let _ = std::fs::rename(&old, &dir);
        }
    }
    dir
}

pub fn model_path(model: WhisperModel) -> PathBuf {
    model_dir().join(model.filename())
}

pub fn is_model_downloaded(model: WhisperModel) -> bool {
    model_path(model).is_file()
}
