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

    pub fn remove_job(&self, id: &str) {
        if let Ok(mut senders) = self.cancel_senders.lock() {
            senders.remove(id);
        }
        if let Ok(mut jobs) = self.jobs.lock() {
            jobs.remove(id);
        }
    }

    pub fn clear_completed(&self) {
        if let Ok(mut jobs) = self.jobs.lock() {
            jobs.retain(|_, j| {
                !matches!(j.status, JobStatus::Complete | JobStatus::Failed | JobStatus::Cancelled)
            });
        }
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
            let permit = manager.semaphore.acquire().await.unwrap();
            manager.update_job_status(&job_id_clone, JobStatus::Downloading);

            let (cancel_tx, cancel_rx) = oneshot::channel::<()>();
            {
                let mut senders = manager.cancel_senders.lock().unwrap();
                senders.insert(job_id_clone.clone(), cancel_tx);
            }

            let (ytdlp_path, ffmpeg_path, aria2c_path) = {
                let state = app_handle.state::<crate::state::AppState>();
                let settings = state.settings.read().unwrap();
                (
                    settings.ytdlp_path.clone(),
                    settings.ffmpeg_path.clone(),
                    settings.aria2c_path.clone(),
                )
            };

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
                    let exit_status = tokio::task::spawn_blocking(move || {
                        spawned.child.lock().unwrap().wait()
                    }).await;

                    match exit_status {
                        Ok(Ok(status)) if status.success() => {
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

                            if config.subtitles.enabled && config.subtitles.mode == SubtitleMode::BurnIn {
                                manager.update_job_status(&job_id_clone, JobStatus::PostProcessing);
                                let out_p = std::path::Path::new(&output_path);
                                if out_p.is_file() {
                                    let stem = out_p.file_stem().unwrap_or_default().to_string_lossy();
                                    let parent = out_p.parent().unwrap_or(std::path::Path::new("."));
                                    let sub_candidate = config
                                        .subtitles
                                        .languages
                                        .first()
                                        .map(|lang| parent.join(format!("{}.{}.srt", stem, lang)))
                                        .filter(|p| p.exists())
                                        .or_else(|| {
                                            let p = parent.join(format!("{}.srt", stem));
                                            if p.exists() { Some(p) } else { None }
                                        });
                                    if let Some(sub_file) = sub_candidate {
                                        let burned_out = crate::ffmpeg_processor::with_suffix(&output_path, "_burned");
                                        let local_dir = crate::downloader::get_binaries_dir(&app_handle);
                                        let ff_path = ffmpeg_path.clone();
                                        let in_vid = output_path.clone();
                                        let srt_str = sub_file.to_string_lossy().to_string();
                                        let out_vid = burned_out.clone();
                                        let burn_res = tokio::task::spawn_blocking(move || {
                                            crate::ffmpeg_processor::burn_subtitles(
                                                ff_path.as_deref(),
                                                Some(&local_dir),
                                                &in_vid,
                                                &srt_str,
                                                &out_vid,
                                            )
                                        })
                                        .await;
                                        if let Ok(Ok(())) = burn_res {
                                            let _ = std::fs::rename(&burned_out, &output_path);
                                        }
                                    }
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

                            // Explicit block so the db lock drops before the Arc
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
                                    DownloadErrorEvent { id: job_id_clone.clone(), message: err },
                                );
                            }
                        }
                        _ => {
                            let err = "Process execution failed".to_string();
                            manager.set_job_error(&job_id_clone, &err);
                            let _ = app_handle.emit(
                                "download:error",
                                DownloadErrorEvent { id: job_id_clone.clone(), message: err },
                            );
                        }
                    }
                }
                Ok(Err(e)) => {
                    let msg = e.to_string();
                    manager.set_job_error(&job_id_clone, &msg);
                    let _ = app_handle.emit(
                        "download:error",
                        DownloadErrorEvent { id: job_id_clone.clone(), message: msg },
                    );
                }
                Err(e) => {
                    let msg = e.to_string();
                    manager.set_job_error(&job_id_clone, &msg);
                    let _ = app_handle.emit(
                        "download:error",
                        DownloadErrorEvent { id: job_id_clone.clone(), message: msg },
                    );
                }
            }

            if let Ok(mut senders) = manager.cancel_senders.lock() {
                senders.remove(&job_id_clone);
            }
            drop(permit);
        });

        job_id
    }
}
