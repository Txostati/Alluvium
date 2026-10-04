// Alluvium — state.rs
// Shared application state, threadsafe behind Arc locks.

use crate::history_manager;
use crate::queue_manager::QueueManager;
use crate::settings_manager;
use crate::types::AppSettings;
use rusqlite::Connection;
use std::sync::{Arc, Mutex, RwLock};
use tauri::Manager;

pub struct AppState {
    pub settings: Arc<RwLock<AppSettings>>,
    pub db: Arc<Mutex<Connection>>,
    pub queue: Arc<QueueManager>,
}

impl AppState {
    pub fn new(app_handle: &tauri::AppHandle) -> Self {
        let settings = settings_manager::load_settings(app_handle);
        let max_concurrent = settings.max_concurrent;
        let db = history_manager::open_db(app_handle).expect("Failed to open history DB");

        AppState {
            settings: Arc::new(RwLock::new(settings)),
            db: Arc::new(Mutex::new(db)),
            queue: Arc::new(QueueManager::new(max_concurrent)),
        }
    }
}
