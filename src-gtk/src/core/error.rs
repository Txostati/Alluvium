use thiserror::Error;

#[derive(Debug, Error, Clone)]
#[allow(dead_code)]
pub enum AppError {
    #[error("IO error: {0}")]
    Io(String),

    #[error("yt-dlp error: {0}")]
    YtDlp(String),

    #[error("ffmpeg error: {0}")]
    Ffmpeg(String),

    #[error("JSON parse error: {0}")]
    JsonParse(String),

    #[error("Download not found: {0}")]
    JobNotFound(String),

    #[error("Binary not found: {0}")]
    BinaryNotFound(String),

    #[error("Settings error: {0}")]
    Settings(String),

    #[error("Database error: {0}")]
    Database(String),

    #[error("Network error: {0}")]
    Network(String),

    #[error("Subtitle pipeline error: {0}")]
    SubtitlePipeline(String),

    #[error("Cancelled")]
    Cancelled,

    #[error("Unknown error: {0}")]
    Unknown(String),
}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        AppError::Io(e.to_string())
    }
}

impl From<serde_json::Error> for AppError {
    fn from(e: serde_json::Error) -> Self {
        AppError::JsonParse(e.to_string())
    }
}

impl From<anyhow::Error> for AppError {
    fn from(e: anyhow::Error) -> Self {
        AppError::Unknown(e.to_string())
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(e: rusqlite::Error) -> Self {
        AppError::Database(e.to_string())
    }
}

impl From<reqwest::Error> for AppError {
    fn from(e: reqwest::Error) -> Self {
        AppError::Network(e.to_string())
    }
}
