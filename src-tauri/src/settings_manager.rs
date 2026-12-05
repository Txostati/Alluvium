// Alluvium — settings_manager.rs
// Persists AppSettings to JSON in the user's app config directory.

use crate::error::AppError;
use crate::types::{AppSettings, Theme};
use std::fs;
use std::path::PathBuf;
use tauri::Manager;

pub fn default_output_dir() -> String {
    if let Some(portable_dir) = crate::downloader::get_portable_dir() {
        let dl = portable_dir.join("downloads");
        fs::create_dir_all(&dl).ok();
        return dl.to_string_lossy().to_string();
    }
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
            theme: Theme::System,
            language: "system".to_string(),
            ytdlp_path: None,
            ffmpeg_path: None,
            ffprobe_path: None,
            whisper_path: None,
            aria2c_path: None,
            proxy: None,
            speed_limit: None,
            sponsor_block_default: None,
            cookies: None,

            write_filename_template: "%(title)s.%(ext)s".to_string(),
            rate_limit_requests: false,
            accent_color: "blue".into(),
            nav_layout: "horizontal".to_string(),
            default_metadata: crate::types::MetadataConfig {
                embed_metadata: true,
                embed_chapters: true,
                embed_thumbnail: true,
                export_thumbnail: false,
                export_description: false,
                export_info_json: false,
                split_chapters: false,
            },

            // System
            prevent_suspend: false,
            history_retention: crate::types::HistoryRetention::OneWeek,
            receive_preview_updates: false,

            // File Handling
            overwrite_existing: true,
            limit_filename_characters: false,
            include_media_id: true,
            use_part_files: true,

            // Default Download Preferences
            include_auto_generated_subs: false,
            include_super_resolution: false,
            preferred_video_codec: None,
            preferred_audio_codec: None,
            preferred_subtitle_format: None,
            preferred_frame_rate: None,

            // Downloader / aria2c
            use_aria2c: false,
            aria2c_max_connections: 16,
            aria2c_min_split_size: 20,

            // Converter / Post-processing
            crop_audio_thumbnails: false,
            remove_source_data: false,
            embed_subtitles_default: true,
            ffmpeg_threads: 0,

            // Advanced
            ytdlp_discovery_args: None,
            ytdlp_download_args: None,
        }
    }
}

fn settings_path(app_handle: &tauri::AppHandle) -> PathBuf {
    let config_dir = crate::downloader::get_portable_dir().unwrap_or_else(|| {
        app_handle
            .path()
            .app_config_dir()
            .expect("Failed to get app config dir")
    });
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
