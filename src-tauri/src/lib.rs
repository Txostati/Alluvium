// Alluvium — lib.rs
// Tauri command registrations and app builder.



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
pub mod downloader;



use crate::error::AppError;
use crate::state::AppState;
use crate::types::*;
use tauri::{AppHandle, Manager, State};

// ─── Media Info Commands ───────────────────────────────────────────────────────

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

// ─── Queue Commands ────────────────────────────────────────────────────────────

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

// ─── History Commands ──────────────────────────────────────────────────────────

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

// ─── Settings Commands ─────────────────────────────────────────────────────────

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

// ─── Binary Commands ───────────────────────────────────────────────────────────

#[tauri::command]
fn check_binary_versions(state: State<'_, AppState>, app: AppHandle) -> BinaryVersions {
    let s = state.settings.read().unwrap();
    let local_dir = crate::downloader::get_binaries_dir(&app);
    binary_manager::check_binary_versions(
        s.ytdlp_path.as_deref(),
        s.ffmpeg_path.as_deref(),
        s.ffprobe_path.as_deref(),
        s.whisper_path.as_deref(),
        Some(&local_dir),
    )
}

#[tauri::command]
async fn update_ytdlp(state: State<'_, AppState>, app: AppHandle) -> Result<(), AppError> {
    let ytdlp_path = {
        let s = state.settings.read().unwrap();
        s.ytdlp_path.clone()
    };
    let local_dir = crate::downloader::get_binaries_dir(&app);
    let binary = binary_manager::get_ytdlp_path(ytdlp_path.as_deref(), Some(&local_dir))
        .ok_or_else(|| AppError::BinaryNotFound("yt-dlp".to_string()))?;
    tokio::task::spawn_blocking(move || {
        std::process::Command::new(&binary)
            .arg("-U")
            .output()
            .map_err(|e| AppError::Io(e.to_string()))
    })
    .await
    .map_err(|e| AppError::Unknown(e.to_string()))??;
    Ok(())
}


// ─── App Builder ───────────────────────────────────────────────────────────────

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
            // History
            get_history,
            clear_history,
            delete_history_item,
            search_history,
            // Settings
            get_settings,
            save_settings,
            // Binaries
            check_binary_versions,
            update_ytdlp,
            downloader::download_ytdlp,
            downloader::download_whisper_cpp,
            downloader::download_ffmpeg,
            downloader::download_whisper_model,
            
            // Subtitles
            subtitle_generator::generate_local_subtitles,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
