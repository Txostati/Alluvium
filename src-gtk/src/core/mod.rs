pub mod binary_manager;
pub mod downloader;
pub mod error;
pub mod ffmpeg_processor;
pub mod history_manager;
pub mod queue_manager;
pub mod settings_manager;
pub mod subtitle_generator;
pub mod torrent_manager;
pub mod types;
pub mod ytdlp_manager;

use crate::core::error::AppError;
use crate::core::queue_manager::QueueManager;
use crate::core::types::{
    AppSettings, BinaryDownloadProgress, DownloadCompleteEvent, DownloadErrorEvent,
    DownloadProgressEvent, HistoryRetention, SubtitleCompleteEvent, SubtitleErrorEvent,
    SubtitleProgressEvent,
};
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};

pub const APP_ID: &str = "com.alluvium.desktop";

#[derive(Debug, Clone)]
pub enum AppEvent {
    DownloadProgress(DownloadProgressEvent),
    DownloadStage { id: String, stage: String },
    DownloadComplete(DownloadCompleteEvent),
    DownloadError(DownloadErrorEvent),
    QueueChanged,
    BinaryProgress(BinaryDownloadProgress),
    SubtitleProgress(SubtitleProgressEvent),
    SubtitleComplete(SubtitleCompleteEvent),
    SubtitleError(SubtitleErrorEvent),
    BinariesUpdated,
    SettingsChanged,
}

pub type EventSender = async_channel::Sender<AppEvent>;
pub type EventReceiver = async_channel::Receiver<AppEvent>;

pub fn emit(tx: &EventSender, ev: AppEvent) {
    let _ = tx.try_send(ev);
}

pub fn get_portable_dir() -> Option<PathBuf> {
    if let Ok(custom) = std::env::var("ALLUVIUM_PORTABLE_DIR") {
        if !custom.trim().is_empty() {
            let p = PathBuf::from(custom);
            std::fs::create_dir_all(&p).ok();
            return Some(p);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            let marker_txt = exe_dir.join("portable.txt");
            let marker_dot = exe_dir.join(".portable");
            if marker_txt.exists()
                || marker_dot.exists()
                || std::env::var("ALLUVIUM_PORTABLE").is_ok()
            {
                let data_dir = exe_dir.join("portable_data");
                std::fs::create_dir_all(&data_dir).ok();
                return Some(data_dir);
            }
        }
    }
    None
}

pub fn app_config_dir() -> PathBuf {
    let dir = get_portable_dir().unwrap_or_else(|| {
        dirs_next::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(APP_ID)
    });
    std::fs::create_dir_all(&dir).ok();
    dir
}

pub fn app_data_dir() -> PathBuf {
    let dir = get_portable_dir().unwrap_or_else(|| {
        dirs_next::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(APP_ID)
    });
    std::fs::create_dir_all(&dir).ok();
    dir
}

pub fn get_binaries_dir() -> PathBuf {
    let path = app_data_dir().join("binaries");
    std::fs::create_dir_all(&path).ok();
    path
}

pub fn open_folder(path: &str) -> Result<(), AppError> {
    let p = std::path::Path::new(path);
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

pub struct AppCore {
    pub settings: Arc<RwLock<AppSettings>>,
    pub db: Arc<Mutex<Connection>>,
    pub queue: Arc<QueueManager>,
    pub events: EventSender,
    pub rt: tokio::runtime::Handle,
}

impl AppCore {
    pub fn new(rt: tokio::runtime::Handle) -> (Arc<Self>, EventReceiver) {
        let (tx, rx) = async_channel::unbounded();
        let settings = settings_manager::load_settings();
        let max_concurrent = settings.max_concurrent.max(1);
        let db = history_manager::open_db().unwrap_or_else(|e| {
            eprintln!("Warning: could not open history DB ({}), falling back to in-memory DB", e);
            let conn = Connection::open_in_memory().expect("in-memory sqlite");
            let _ = history_manager::init_schema_pub(&conn);
            conn
        });
        let retention_days: Option<i64> = match settings.history_retention {
            HistoryRetention::OneDay => Some(1),
            HistoryRetention::OneWeek => Some(7),
            HistoryRetention::OneMonth => Some(30),
            HistoryRetention::ThreeMonths => Some(90),
            HistoryRetention::SixMonths => Some(180),
            HistoryRetention::OneYear => Some(365),
            HistoryRetention::Forever => None,
        };
        if let Some(days) = retention_days {
            let cutoff = chrono::Utc::now().timestamp() - days * 86_400;
            let _ = history_manager::prune_older_than(&db, cutoff);
        }
        let core = Arc::new(AppCore {
            settings: Arc::new(RwLock::new(settings)),
            db: Arc::new(Mutex::new(db)),
            queue: Arc::new(QueueManager::new(max_concurrent)),
            events: tx,
            rt,
        });
        (core, rx)
    }

    pub fn save_settings(&self, updated: AppSettings) -> Result<(), AppError> {
        settings_manager::save_settings(&updated)?;
        self.queue.set_max_concurrent(updated.max_concurrent);
        {
            let mut s = self.settings.write().unwrap();
            *s = updated;
        }
        emit(&self.events, AppEvent::SettingsChanged);
        Ok(())
    }
}
