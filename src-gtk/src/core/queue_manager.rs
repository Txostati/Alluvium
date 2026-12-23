use crate::core::error::AppError;
use crate::core::types::{
    AppSettings, DownloadCompleteEvent, DownloadConfig, DownloadErrorEvent, DownloadJob,
    DownloadType, HistoryItem, JobStatus, SubtitleMode,
};
use crate::core::{emit, ffmpeg_processor, get_binaries_dir, history_manager, torrent_manager, ytdlp_manager, AppEvent, EventSender};
use chrono::Utc;
use rusqlite::Connection;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;
use tokio::sync::{oneshot, Notify};
use uuid::Uuid;

pub struct QueueManager {
    pub jobs: Arc<Mutex<HashMap<String, DownloadJob>>>,
    pub cancel_senders: Arc<Mutex<HashMap<String, oneshot::Sender<()>>>>,
    active_slots: Arc<AtomicUsize>,
    max_concurrent: Arc<AtomicUsize>,
    slot_notify: Arc<Notify>,
}

impl QueueManager {
    pub fn new(max_concurrent: u32) -> Self {
        QueueManager {
            jobs: Arc::new(Mutex::new(HashMap::new())),
            cancel_senders: Arc::new(Mutex::new(HashMap::new())),
            active_slots: Arc::new(AtomicUsize::new(0)),
            max_concurrent: Arc::new(AtomicUsize::new(max_concurrent.max(1) as usize)),
            slot_notify: Arc::new(Notify::new()),
        }
    }

    pub fn set_max_concurrent(&self, limit: u32) {
        self.max_concurrent
            .store(limit.max(1) as usize, Ordering::SeqCst);
        self.slot_notify.notify_waiters();
    }

    async fn acquire_slot(&self) {
        loop {
            let max = self.max_concurrent.load(Ordering::SeqCst).max(1);
            let cur = self.active_slots.load(Ordering::SeqCst);
            if cur < max {
                if self
                    .active_slots
                    .compare_exchange(cur, cur + 1, Ordering::SeqCst, Ordering::SeqCst)
                    .is_ok()
                {
                    return;
                }
            } else {
                self.slot_notify.notified().await;
            }
        }
    }

    fn release_slot(&self) {
        self.active_slots.fetch_sub(1, Ordering::SeqCst);
        self.slot_notify.notify_waiters();
    }

    pub fn get_all_jobs(&self) -> Vec<DownloadJob> {
        let jobs = self.jobs.lock().unwrap();
        let mut list: Vec<DownloadJob> = jobs.values().cloned().collect();
        list.sort_by(|a, b| {
            let a_active = is_active(&a.status);
            let b_active = is_active(&b.status);
            b_active
                .cmp(&a_active)
                .then_with(|| b.created_at.cmp(&a.created_at))
        });
        list
    }

    pub fn get_job(&self, id: &str) -> Option<DownloadJob> {
        self.jobs.lock().unwrap().get(id).cloned()
    }

    pub fn update_progress(&self, id: &str, percent: f64, speed: Option<String>, eta: Option<String>, file_size: Option<String>) {
        if let Ok(mut jobs) = self.jobs.lock() {
            if let Some(job) = jobs.get_mut(id) {
                if matches!(job.status, JobStatus::Cancelled | JobStatus::Complete | JobStatus::Failed) {
                    return;
                }
                job.status = JobStatus::Downloading;
                job.progress = percent;
                job.speed = speed;
                job.eta = eta;
                job.file_size = file_size;
            }
        }
    }

    pub fn set_post_processing(&self, id: &str) {
        if let Ok(mut jobs) = self.jobs.lock() {
            if let Some(job) = jobs.get_mut(id) {
                if matches!(job.status, JobStatus::Cancelled | JobStatus::Complete | JobStatus::Failed) {
                    return;
                }
                job.status = JobStatus::PostProcessing;
                job.progress = 100.0;
                job.speed = None;
                job.eta = None;
            }
        }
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
                job.speed = None;
                job.eta = None;
            }
        }
    }

    pub fn cancel_job(&self, id: &str, events: &EventSender) -> Result<(), AppError> {
        let sender = self.cancel_senders.lock().unwrap().remove(id);
        if let Some(tx) = sender {
            let _ = tx.send(());
        }
        self.update_job_status(id, JobStatus::Cancelled);
        emit(events, AppEvent::QueueChanged);
        Ok(())
    }

    pub fn remove_job(&self, id: &str, events: &EventSender) {
        if let Ok(mut senders) = self.cancel_senders.lock() {
            senders.remove(id);
        }
        if let Ok(mut jobs) = self.jobs.lock() {
            jobs.remove(id);
        }
        emit(events, AppEvent::QueueChanged);
    }

    pub fn clear_completed(&self, events: &EventSender) {
        if let Ok(mut jobs) = self.jobs.lock() {
            jobs.retain(|_, j| {
                !matches!(
                    j.status,
                    JobStatus::Complete | JobStatus::Failed | JobStatus::Cancelled
                )
            });
        }
        emit(events, AppEvent::QueueChanged);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn enqueue(
        self: &Arc<Self>,
        rt: &tokio::runtime::Handle,
        url: String,
        config: DownloadConfig,
        title: String,
        thumbnail: Option<String>,
        platform: String,
        settings_arc: Arc<RwLock<AppSettings>>,
        db_arc: Arc<Mutex<Connection>>,
        events: EventSender,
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
        emit(&events, AppEvent::QueueChanged);

        let manager = self.clone();
        let job_id_clone = job_id.clone();

        rt.spawn(async move {
            manager.acquire_slot().await;
            let already_cancelled = {
                let jobs = manager.jobs.lock().unwrap();
                jobs.get(&job_id_clone)
                    .map(|j| j.status == JobStatus::Cancelled)
                    .unwrap_or(true)
            };
            if already_cancelled {
                manager.release_slot();
                return;
            }
            manager.update_job_status(&job_id_clone, JobStatus::Downloading);
            emit(&events, AppEvent::QueueChanged);

            let (cancel_tx, cancel_rx) = oneshot::channel::<()>();
            {
                let mut senders = manager.cancel_senders.lock().unwrap();
                senders.insert(job_id_clone.clone(), cancel_tx);
            }

            let (ytdlp_path, ffmpeg_path, aria2c_path) = {
                let s = settings_arc.read().unwrap();
                (
                    s.ytdlp_path.clone(),
                    s.ffmpeg_path.clone(),
                    s.aria2c_path.clone(),
                )
            };

            let result = tokio::task::spawn_blocking({
                let url_clone = url.clone();
                let config_clone = config.clone();
                let job_id_inner = job_id_clone.clone();
                let events_inner = events.clone();
                let yt_path = ytdlp_path.clone();
                let ff_path = ffmpeg_path.clone();
                let a2_path = aria2c_path.clone();

                move || {
                    if config_clone.download_type == DownloadType::Torrent {
                        torrent_manager::spawn_torrent_download(
                            &url_clone,
                            &config_clone,
                            job_id_inner,
                            a2_path.as_deref(),
                            events_inner,
                            cancel_rx,
                        )
                    } else {
                        ytdlp_manager::spawn_download(
                            &url_clone,
                            &config_clone,
                            job_id_inner,
                            yt_path.as_deref(),
                            ff_path.as_deref(),
                            events_inner,
                            cancel_rx,
                        )
                    }
                }
            })
            .await;

            match result {
                Ok(Ok(mut spawned)) => {
                    // Poll try_wait while releasing the mutex between polls so cancel_rx can kill(),
                    // then join stdout/stderr reader threads before marking complete so no trailing progress events race completion
                    let child_wait = spawned.child.clone();
                    let stdout_h = spawned.stdout_handle.take();
                    let stderr_h = spawned.stderr_handle.take();
                    let exit_status = tokio::task::spawn_blocking(move || {
                        let status = loop {
                            let poll = {
                                let mut guard = child_wait.lock().unwrap();
                                guard.try_wait()
                            };
                            match poll {
                                Ok(Some(st)) => break Ok(st),
                                Ok(None) => std::thread::sleep(Duration::from_millis(80)),
                                Err(e) => break Err(e),
                            }
                        };
                        if let Some(h) = stdout_h {
                            let _ = h.join();
                        }
                        if let Some(h) = stderr_h {
                            let _ = h.join();
                        }
                        status
                    })
                    .await;

                    match exit_status {
                        Ok(Ok(status)) if status.success() => {
                            let output_path = {
                                let detected = spawned.detected_output_path.lock().unwrap().clone();
                                if let Some(p) = detected {
                                    p
                                } else {
                                    manager
                                        .get_job(&job_id_clone)
                                        .and_then(|j| j.output_path)
                                        .filter(|p| !p.is_empty())
                                        .unwrap_or_else(|| config.output_dir.clone())
                                }
                            };

                            if config.subtitles.enabled
                                && config.subtitles.mode == SubtitleMode::BurnIn
                            {
                                manager.update_job_status(&job_id_clone, JobStatus::PostProcessing);
                                emit(&events, AppEvent::QueueChanged);
                                let out_p = std::path::Path::new(&output_path);
                                if out_p.is_file() {
                                    let stem =
                                        out_p.file_stem().unwrap_or_default().to_string_lossy();
                                    let parent = out_p.parent().unwrap_or(std::path::Path::new("."));
                                    let sub_ext = match config.subtitles.format {
                                        crate::core::types::SubtitleFormat::Vtt => "vtt",
                                        crate::core::types::SubtitleFormat::Ass => "ass",
                                        crate::core::types::SubtitleFormat::Srt => "srt",
                                    };
                                    let sub_candidate = config
                                        .subtitles
                                        .languages
                                        .first()
                                        .and_then(|lang| {
                                            let p1 = parent.join(format!("{}.{}.{}", stem, lang, sub_ext));
                                            if p1.exists() {
                                                return Some(p1);
                                            }
                                            let p2 = parent.join(format!("{}.{}.srt", stem, lang));
                                            if p2.exists() { Some(p2) } else { None }
                                        })
                                        .or_else(|| {
                                            let p1 = parent.join(format!("{}.{}", stem, sub_ext));
                                            if p1.exists() {
                                                return Some(p1);
                                            }
                                            let p2 = parent.join(format!("{}.srt", stem));
                                            if p2.exists() { Some(p2) } else { None }
                                        });
                                    if let Some(sub_file) = sub_candidate {
                                        let burned_out =
                                            ffmpeg_processor::with_suffix(&output_path, "_burned");
                                        let local_dir = get_binaries_dir();
                                        let ff_path = ffmpeg_path.clone();
                                        let in_vid = output_path.clone();
                                        let srt_str = sub_file.to_string_lossy().to_string();
                                        let out_vid = burned_out.clone();
                                        let burn_res = tokio::task::spawn_blocking(move || {
                                            ffmpeg_processor::burn_subtitles(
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

                            let file_size = std::fs::metadata(&output_path)
                                .ok()
                                .filter(|m| m.is_file())
                                .map(|m| m.len() as i64);

                            manager.set_job_complete(&job_id_clone, &output_path);

                            if let Ok(ref conn) = db_arc.lock() {
                                let _ = history_manager::insert_history(
                                    conn,
                                    &HistoryItem {
                                        id: job_id_clone.clone(),
                                        url: url.clone(),
                                        title: title.clone(),
                                        thumbnail: thumbnail.clone(),
                                        platform: platform.clone(),
                                        output_path: output_path.clone(),
                                        file_size,
                                        duration: None,
                                        completed_at: Utc::now().timestamp(),
                                        config_json: serde_json::to_string(&config)
                                            .unwrap_or_default(),
                                    },
                                );
                            }

                            emit(
                                &events,
                                AppEvent::DownloadComplete(DownloadCompleteEvent {
                                    id: job_id_clone.clone(),
                                    output_path,
                                    file_size,
                                }),
                            );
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
                                } else if let Some(msg) =
                                    spawned.last_error_line.lock().unwrap().clone()
                                {
                                    msg
                                } else {
                                    "yt-dlp exited with non-zero status".to_string()
                                };
                                manager.set_job_error(&job_id_clone, &err);
                                emit(
                                    &events,
                                    AppEvent::DownloadError(DownloadErrorEvent {
                                        id: job_id_clone.clone(),
                                        message: err,
                                    }),
                                );
                            }
                        }
                        _ => {
                            let err = "Process execution failed".to_string();
                            manager.set_job_error(&job_id_clone, &err);
                            emit(
                                &events,
                                AppEvent::DownloadError(DownloadErrorEvent {
                                    id: job_id_clone.clone(),
                                    message: err,
                                }),
                            );
                        }
                    }
                }
                Ok(Err(e)) => {
                    let msg = e.to_string();
                    manager.set_job_error(&job_id_clone, &msg);
                    emit(
                        &events,
                        AppEvent::DownloadError(DownloadErrorEvent {
                            id: job_id_clone.clone(),
                            message: msg,
                        }),
                    );
                }
                Err(e) => {
                    let msg = e.to_string();
                    manager.set_job_error(&job_id_clone, &msg);
                    emit(
                        &events,
                        AppEvent::DownloadError(DownloadErrorEvent {
                            id: job_id_clone.clone(),
                            message: msg,
                        }),
                    );
                }
            }

            if let Ok(mut senders) = manager.cancel_senders.lock() {
                senders.remove(&job_id_clone);
            }
            manager.release_slot();
        });

        job_id
    }
}

pub fn is_active(status: &JobStatus) -> bool {
    matches!(
        status,
        JobStatus::Queued
            | JobStatus::FetchingInfo
            | JobStatus::Downloading
            | JobStatus::PostProcessing
    )
}
