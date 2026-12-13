pub mod subtitle_generator;
pub mod binary_manager;
pub mod error;
pub mod ffmpeg_processor;
pub mod history_manager;
pub mod queue_manager;
pub mod settings_manager;
pub mod state;
pub mod types;
pub mod ytdlp_manager;
pub mod torrent_manager;
pub mod downloader;



use crate::error::AppError;
use crate::state::AppState;
use crate::types::*;
use tauri::{AppHandle, Manager, State};

#[tauri::command]
async fn fetch_media_info(
    url: String,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<MediaInfo, AppError> {
    let local_dir = crate::downloader::get_binaries_dir(&app);
    let ytdlp_path = {
        let s = state.settings.read().unwrap();
        s.ytdlp_path.clone()
    };
    tokio::task::spawn_blocking(move || {
        ytdlp_manager::fetch_media_info(&url, ytdlp_path.as_deref(), Some(&local_dir))
    })
    .await
    .map_err(|e| AppError::Unknown(e.to_string()))?
}

#[tauri::command]
async fn fetch_playlist_info(
    url: String,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<Vec<PlaylistEntry>, AppError> {
    let local_dir = crate::downloader::get_binaries_dir(&app);
    let ytdlp_path = {
        let s = state.settings.read().unwrap();
        s.ytdlp_path.clone()
    };
    tokio::task::spawn_blocking(move || {
        ytdlp_manager::fetch_playlist_info(&url, ytdlp_path.as_deref(), Some(&local_dir))
    })
    .await
    .map_err(|e| AppError::Unknown(e.to_string()))?
}

#[tauri::command]
async fn add_to_queue(
    url: String,
    config: DownloadConfig,
    title: String,
    thumbnail: Option<String>,
    platform: String,
    state: State<'_, AppState>,
    app_handle: AppHandle,
) -> Result<String, AppError> {
    let job_id = state.queue.enqueue(
        url,
        config,
        title,
        thumbnail,
        platform,
        app_handle,
    );
    Ok(job_id)
}

#[tauri::command]
fn get_queue(state: State<'_, AppState>) -> Vec<DownloadJob> {
    state.queue.get_all_jobs()
}

#[tauri::command]
fn cancel_job(job_id: String, state: State<'_, AppState>) -> Result<(), AppError> {
    state.queue.cancel_job(&job_id)
}

#[tauri::command]
fn remove_job(job_id: String, state: State<'_, AppState>) {
    state.queue.remove_job(&job_id);
}

#[tauri::command]
fn clear_completed_jobs(state: State<'_, AppState>) {
    state.queue.clear_completed();
}

#[tauri::command]
fn get_history(
    page: u32,
    limit: u32,
    state: State<'_, AppState>,
) -> Result<Vec<HistoryItem>, AppError> {
    let conn = state.db.lock().unwrap();
    history_manager::get_history(&conn, page, limit)
}

#[tauri::command]
fn clear_history(state: State<'_, AppState>) -> Result<(), AppError> {
    let conn = state.db.lock().unwrap();
    history_manager::clear_history(&conn)
}

#[tauri::command]
fn delete_history_item(id: String, state: State<'_, AppState>) -> Result<(), AppError> {
    let conn = state.db.lock().unwrap();
    history_manager::delete_history_item(&conn, &id)
}

#[tauri::command]
fn search_history(query: String, state: State<'_, AppState>) -> Result<Vec<HistoryItem>, AppError> {
    let conn = state.db.lock().unwrap();
    history_manager::search_history(&conn, &query)
}

#[tauri::command]
fn open_folder(path: String) -> Result<(), AppError> {
    let p = std::path::Path::new(&path);
    let target_dir = if p.is_dir() {
        p.to_path_buf()
    } else if let Some(parent) = p.parent() {
        if parent.exists() {
            parent.to_path_buf()
        } else {
            p.to_path_buf()
        }
    } else {
        p.to_path_buf()
    };

    #[cfg(target_os = "windows")]
    {
        if p.is_file() {
            std::process::Command::new("explorer")
                .arg(format!("/select,\"{}\"", p.display()))
                .spawn()
                .map_err(|e| AppError::Io(e.to_string()))?;
            return Ok(());
        }
        std::process::Command::new("explorer")
            .arg(&target_dir)
            .spawn()
            .map_err(|e| AppError::Io(e.to_string()))?;
        return Ok(());
    }

    #[cfg(target_os = "macos")]
    {
        if p.is_file() {
            std::process::Command::new("open")
                .arg("-R")
                .arg(p)
                .spawn()
                .map_err(|e| AppError::Io(e.to_string()))?;
            return Ok(());
        }
        std::process::Command::new("open")
            .arg(&target_dir)
            .spawn()
            .map_err(|e| AppError::Io(e.to_string()))?;
        return Ok(());
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(&target_dir)
            .spawn()
            .map_err(|e| AppError::Io(e.to_string()))?;
        Ok(())
    }
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> AppSettings {
    state.settings.read().unwrap().clone()
}

#[tauri::command]
fn save_settings(
    settings: AppSettings,
    state: State<'_, AppState>,
    app_handle: AppHandle,
) -> Result<(), AppError> {
    settings_manager::save_settings(&app_handle, &settings)?;
    let mut s = state.settings.write().unwrap();
    *s = settings;
    Ok(())
}

#[tauri::command]
async fn check_binary_versions(
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<BinaryVersions, AppError> {
    let (ytdlp_path, ffmpeg_path, ffprobe_path, whisper_path, aria2c_path) = {
        let s = state.settings.read().unwrap();
        (
            s.ytdlp_path.clone(),
            s.ffmpeg_path.clone(),
            s.ffprobe_path.clone(),
            s.whisper_path.clone(),
            s.aria2c_path.clone(),
        )
    };
    let local_dir = crate::downloader::get_binaries_dir(&app);
    tokio::task::spawn_blocking(move || {
        binary_manager::check_binary_versions(
            ytdlp_path.as_deref(),
            ffmpeg_path.as_deref(),
            ffprobe_path.as_deref(),
            whisper_path.as_deref(),
            aria2c_path.as_deref(),
            Some(&local_dir),
        )
    })
    .await
    .map_err(|e| AppError::Unknown(e.to_string()))
}

#[tauri::command]
async fn update_ytdlp(state: State<'_, AppState>, app: AppHandle) -> Result<(), AppError> {
    let custom_ytdlp_path = {
        let s = state.settings.read().unwrap();
        s.ytdlp_path.clone()
    };

    if let Some(ref custom_path) = custom_ytdlp_path {
        if !custom_path.trim().is_empty() {
            let local_dir = crate::downloader::get_binaries_dir(&app);
            if let Some(binary) = binary_manager::get_ytdlp_path(Some(custom_path), Some(&local_dir)) {
                let res = tokio::task::spawn_blocking(move || {
                    std::process::Command::new(&binary)
                        .arg("-U")
                        .output()
                        .map_err(|e| AppError::Io(e.to_string()))
                })
                .await
                .map_err(|e| AppError::Unknown(e.to_string()))?;
                if let Ok(out) = res {
                    if out.status.success() {
                        return Ok(());
                    }
                }
            }
        }
    }

    downloader::download_ytdlp(app).await?;
    Ok(())
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct PlatformInfo {
    os: String,
    desktop: Option<String>,
}

#[tauri::command]
fn get_platform_info() -> PlatformInfo {
    let os = std::env::consts::OS.to_string();
    let desktop = if os == "linux" {
        std::env::var("XDG_CURRENT_DESKTOP")
            .or_else(|_| std::env::var("DESKTOP_SESSION"))
            .ok()
            .map(|s| s.to_lowercase())
    } else {
        None
    };
    PlatformInfo { os, desktop }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let app_state = AppState::new(app.handle());
            app.manage(app_state);
            if let Some(window) = app.get_webview_window("main") {
                if let Some(icon) = app.default_window_icon() {
                    let _ = window.set_icon(icon.clone());
                }
                #[cfg(target_os = "linux")]
                {
                    use webkit2gtk::{CacheModel, SettingsExt, WebContextExt, WebViewExt};
                    let _ = window.with_webview(|wv| {
                        let view = wv.inner();
                        if let Some(ctx) = view.context() {
                            ctx.set_cache_model(CacheModel::DocumentViewer);
                        }
                        if let Some(settings) = view.settings() {
                            settings.set_enable_page_cache(false);
                            settings.set_enable_webgl(false);
                            settings.set_enable_webaudio(false);
                        }
                    });
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Media info
            fetch_media_info,
            fetch_playlist_info,
            // Queue
            add_to_queue,
            get_queue,
            cancel_job,
            remove_job,
            clear_completed_jobs,
            // History
            get_history,
            clear_history,
            delete_history_item,
            search_history,
            // Settings
            get_settings,
            save_settings,
            open_folder,
            get_platform_info,
            // Binaries
            check_binary_versions,
            update_ytdlp,
            downloader::check_binary_updates,
            downloader::download_ytdlp,
            downloader::download_whisper_cpp,
            downloader::download_ffmpeg,
            downloader::download_whisper_model,
            downloader::download_aria2c,
            
            // Subtitles
            subtitle_generator::generate_local_subtitles,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
