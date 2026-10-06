// Alluvium — settings_manager.rs
// Persists AppSettings to JSON in the user's app config directory.

use crate::error::AppError;
use crate::types::{AppSettings, Theme};
use std::fs;
use std::path::PathBuf;
use tauri::Manager;

pub fn default_output_dir() -> String {
    dirs_next::video_dir()
        .or_else(dirs_next::download_dir)
        .unwrap_or_else(|| PathBuf::from("."))
        .to_string_lossy()
        .to_string()
}

impl Default for AppSettings {
    fn default() -> Self {
        AppSettings {
            output_dir: default_output_dir(),
            max_concurrent: 3,
            fragment_concurrency: 4,
            theme: Theme::Dark,
            language: "en".to_string(),
            ytdlp_path: None,
            ffmpeg_path: None,
            ffprobe_path: None,
            whisper_path: None,
            proxy: None,
            speed_limit: None,
            sponsor_block_default: None,
            cookies: None,

            write_filename_template: "%(title)s.%(ext)s".to_string(),
            rate_limit_requests: false,
            accent_color: "turquoise".into(),
            default_metadata: crate::types::MetadataConfig {
                embed_metadata: true,
                embed_chapters: true,
                embed_thumbnail: false,
                export_thumbnail: false,
                export_description: false,
                export_info_json: false,
                split_chapters: false,
            },
        }
    }
}

fn settings_path(app_handle: &tauri::AppHandle) -> PathBuf {
    let config_dir = app_handle
        .path()
        .app_config_dir()
        .expect("Failed to get app config dir");
    fs::create_dir_all(&config_dir).ok();
    config_dir.join("settings.json")
}

pub fn load_settings(app_handle: &tauri::AppHandle) -> AppSettings {
    let path = settings_path(app_handle);
    if let Ok(data) = fs::read_to_string(&path) {
        serde_json::from_str(&data).unwrap_or_default()
    } else {
        AppSettings::default()
    }
}

pub fn save_settings(
    app_handle: &tauri::AppHandle,
    settings: &AppSettings,
) -> Result<(), AppError> {
    let path = settings_path(app_handle);
    let data = serde_json::to_string_pretty(settings)?;
    fs::write(path, data)?;
    Ok(())
}
