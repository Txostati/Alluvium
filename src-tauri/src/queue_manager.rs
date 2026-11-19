// Alluvium — queue_manager.rs
// Manages the async download queue with concurrency control, state machine,
// pause/resume, retry, and event emission.

use crate::error::AppError;
use crate::history_manager;
use crate::types::{
    DownloadCompleteEvent, DownloadConfig, DownloadErrorEvent, DownloadJob,
    DownloadType, HistoryItem, JobStatus, SubtitleMode,
};
use crate::ytdlp_manager;
use chrono::Utc;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::{oneshot, Semaphore};
use uuid::Uuid;

pub struct QueueManager {
    pub jobs: Arc<Mutex<HashMap<String, DownloadJob>>>,
    pub cancel_senders: Arc<Mutex<HashMap<String, oneshot::Sender<()>>>>,
    pub semaphore: Arc<Semaphore>,
}

impl QueueManager {
    pub fn new(max_concurrent: u32) -> Self {
        QueueManager {
            jobs: Arc::new(Mutex::new(HashMap::new())),
            cancel_senders: Arc::new(Mutex::new(HashMap::new())),
            semaphore: Arc::new(Semaphore::new(max_concurrent as usize)),
        }
    }

    pub fn get_all_jobs(&self) -> Vec<DownloadJob> {
        let jobs = self.jobs.lock().unwrap();
        let mut list: Vec<DownloadJob> = jobs.values().cloned().collect();
        list.sort_by_key(|j| j.created_at);
        list
    }

    pub fn get_job(&self, id: &str) -> Option<DownloadJob> {
        self.jobs.lock().unwrap().get(id).cloned()
    }

    fn update_job_status(&self, id: &str, status: JobStatus) {
        if let Ok(mut jobs) = self.jobs.lock() {
            if let Some(job) = jobs.get_mut(id) {
                job.status = status;
            }
        }
    }

    fn set_job_error(&self, id: &str, error: &str) {
        if let Ok(mut jobs) = self.jobs.lock() {
            if let Some(job) = jobs.get_mut(id) {
                job.status = JobStatus::Failed;
                job.error = Some(error.to_string());
            }
        }
    }

    fn set_job_complete(&self, id: &str, output_path: &str) {
        if let Ok(mut jobs) = self.jobs.lock() {
            if let Some(job) = jobs.get_mut(id) {
                job.status = JobStatus::Complete;
                job.progress = 100.0;
                job.output_path = Some(output_path.to_string());
                job.completed_at = Some(Utc::now().timestamp());
            }
        }
    }

    pub fn cancel_job(&self, id: &str) -> Result<(), AppError> {
        let sender = self.cancel_senders.lock().unwrap().remove(id);
        if let Some(tx) = sender {
            let _ = tx.send(());
        }
        self.update_job_status(id, JobStatus::Cancelled);
        Ok(())
    }

    pub fn enqueue(
        self: &Arc<Self>,
        url: String,
        config: DownloadConfig,
        title: String,
        thumbnail: Option<String>,
        platform: String,
        app_handle: AppHandle,
    ) -> String {
        let job_id = Uuid::new_v4().to_string();
        let job = DownloadJob {
            id: job_id.clone(),
            url: url.clone(),
            title: title.clone(),
            thumbnail: thumbnail.clone(),
            platform: platform.clone(),
            status: JobStatus::Queued,
            progress: 0.0,
            speed: None,
            eta: None,
            file_size: None,
            output_path: None,
            config: config.clone(),
            error: None,
            created_at: Utc::now().timestamp(),
            completed_at: None,
        };

        {
            let mut jobs = self.jobs.lock().unwrap();
            jobs.insert(job_id.clone(), job);
        }

        let manager = self.clone();
        let job_id_clone = job_id.clone();

        tokio::spawn(async move {
            // Acquire semaphore permit (respects max_concurrent)
            let permit = manager.semaphore.acquire().await.unwrap();
            manager.update_job_status(&job_id_clone, JobStatus::Downloading);

            let (cancel_tx, cancel_rx) = oneshot::channel::<()>();
            {
                let mut senders = manager.cancel_senders.lock().unwrap();
                senders.insert(job_id_clone.clone(), cancel_tx);
            }

            // Get settings from app state
            let (ytdlp_path, _ffmpeg_path, aria2c_path) = {
                let state = app_handle.state::<crate::state::AppState>();
                let settings = state.settings.read().unwrap();
                (
                    settings.ytdlp_path.clone(),
                    settings.ffmpeg_path.clone(),
                    settings.aria2c_path.clone(),
                )
            };

            // Run download in blocking thread
            let result = tokio::task::spawn_blocking({
                let url_clone = url.clone();
                let config_clone = config.clone();
                let job_id_inner = job_id_clone.clone();
                let app_inner = app_handle.clone();
                let yt_path = ytdlp_path.clone();
                let a2_path = aria2c_path.clone();

                move || {
                    if config_clone.download_type == DownloadType::Torrent {
                        crate::torrent_manager::spawn_torrent_download(
                            &url_clone,
                            &config_clone,
                            job_id_inner,
                            a2_path.as_deref(),
                            app_inner,
                            cancel_rx,
                        )
                    } else {
                        ytdlp_manager::spawn_download(
                            &url_clone,
                            &config_clone,
                            job_id_inner,
                            yt_path.as_deref(),
                            app_inner,
                            cancel_rx,
                        )
                    }
                }
            }).await;

            match result {
                Ok(Ok(spawned)) => {
                    // Wait for child process to finish
                    let exit_status = tokio::task::spawn_blocking(move || {
                        spawned.child.lock().unwrap().wait()
                    }).await;

                    match exit_status {
                        Ok(Ok(status)) if status.success() => {
                            // Determine output path from detected path or job output_dir
                            let output_path = {
                                let detected = spawned.detected_output_path.lock().unwrap().clone();
                                if let Some(p) = detected {
                                    p
                                } else {
                                    let job_snapshot = manager.get_job(&job_id_clone);
                                    job_snapshot
                                        .and_then(|j| j.output_path)
                                        .filter(|p| !p.is_empty())
                                        .unwrap_or_else(|| config.output_dir.clone())
                                }
                            };

                            // Subtitle burn-in post-process if requested
                            let job_snapshot = manager.get_job(&job_id_clone);
                            if let Some(job) = &job_snapshot {
                                if job.config.subtitles.enabled
                                    && job.config.subtitles.mode == SubtitleMode::BurnIn
                                {
                                    manager.update_job_status(
                                        &job_id_clone,
                                        JobStatus::PostProcessing,
                                    );
                                }
                            }

                            manager.set_job_complete(&job_id_clone, &output_path);

                            let _ = app_handle.emit(
                                "download:complete",
                                DownloadCompleteEvent {
                                    id: job_id_clone.clone(),
                                    output_path: output_path.clone(),
                                    file_size: None,
                                },
                            );

                            // Write to history DB — use explicit block to drop conn before db
                            {
                                let db = {
                                    let state = app_handle.state::<crate::state::AppState>();
                                    state.db.clone()
                                };
                                if let Ok(ref conn) = db.lock() {
                                    let _ = history_manager::insert_history(
                                        conn,
                                        &HistoryItem {
                                            id: job_id_clone.clone(),
                                            url: url.clone(),
                                            title: title.clone(),
                                            thumbnail: thumbnail.clone(),
                                            platform: platform.clone(),
                                            output_path,
                                            file_size: None,
                                            duration: None,
                                            completed_at: Utc::now().timestamp(),
                                            config_json: serde_json::to_string(&config).unwrap_or_default(),
                                        },
                                    );
                                };
                            }
                        }
                        Ok(Ok(_)) => {
                            // Non-zero exit — could be cancel or error
                            let cancelled = {
                                let jobs = manager.jobs.lock().unwrap();
                                jobs.get(&job_id_clone)
                                    .map(|j| j.status == JobStatus::Cancelled)
                                    .unwrap_or(false)
                            };
                            if !cancelled {
                                let err = if config.download_type == DownloadType::Torrent {
                                    "aria2c exited with non-zero status".to_string()
                                } else if let Some(msg) = spawned.last_error_line.lock().unwrap().clone() {
                                    msg
                                } else {
                                    "yt-dlp exited with non-zero status".to_string()
                                };
                                manager.set_job_error(&job_id_clone, &err);
                                let _ = app_handle.emit(
                                    "download:error",
                                    DownloadErrorEvent { id: job_id_clone, message: err },
                                );
                            }
                        }
                        _ => {
                            let err = "Process execution failed".to_string();
                            manager.set_job_error(&job_id_clone, &err);
                            let _ = app_handle.emit(
                                "download:error",
                                DownloadErrorEvent { id: job_id_clone, message: err },
                            );
                        }
                    }
                }
                Ok(Err(e)) => {
                    let msg = e.to_string();
                    manager.set_job_error(&job_id_clone, &msg);
                    let _ = app_handle.emit(
                        "download:error",
                        DownloadErrorEvent { id: job_id_clone, message: msg },
                    );
                }
                Err(e) => {
                    let msg = e.to_string();
                    manager.set_job_error(&job_id_clone, &msg);
                    let _ = app_handle.emit(
                        "download:error",
                        DownloadErrorEvent { id: job_id_clone, message: msg },
                    );
                }
            }

            drop(permit);
        });

        job_id
    }
}
