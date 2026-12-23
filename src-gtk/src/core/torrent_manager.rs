use crate::core::binary_manager::get_aria2c_path;
use crate::core::error::AppError;
use crate::core::types::{DownloadConfig, DownloadProgressEvent};
use crate::core::ytdlp_manager::SpawnedDownload;
use crate::core::{emit, get_binaries_dir, AppEvent, EventSender};
use regex::Regex;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::oneshot;

const PUBLIC_TRACKERS: &str = "\
udp://tracker.opentrackr.org:1337/announce,\
udp://open.stealth.si:80/announce,\
udp://tracker.torrent.eu.org:451/announce,\
udp://explodie.org:6969/announce,\
http://tracker.openbittorrent.com:80/announce,\
udp://tracker.coppersurfer.tk:6969/announce";

static ARIA2_LINE_RE: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| {
    Regex::new(r"\[#\w+\s+([\d.]+\w+)/([\d.]+\w+)(?:\((\d+(?:\.\d+)?)%\))?.*?CN:(\d+)(?:.*?SD:(\d+))?.*?DL:([\d.]+\w+)(?:.*?ETA:([0-9a-zA-Z]+))?").unwrap()
});

pub fn spawn_torrent_download(
    url_or_path: &str,
    config: &DownloadConfig,
    job_id: String,
    aria2c_path: Option<&str>,
    events: EventSender,
    cancel_rx: oneshot::Receiver<()>,
) -> Result<SpawnedDownload, AppError> {
    let local_dir = get_binaries_dir();
    let binary = get_aria2c_path(aria2c_path, Some(&local_dir)).ok_or_else(|| {
        AppError::BinaryNotFound("aria2c (required for BitTorrent / Magnet downloads)".to_string())
    })?;

    let mut args = vec![
        format!("--dir={}", config.output_dir),
        "--enable-dht=true".to_string(),
        "--dht-listen-port=6881-6999".to_string(),
        "--listen-port=6881-6999".to_string(),
        "--enable-peer-exchange=true".to_string(),
        "--bt-enable-lpd=true".to_string(),
        "--seed-time=0".to_string(),
        "--summary-interval=1".to_string(),
        "--file-allocation=none".to_string(),
        "--follow-torrent=mem".to_string(),
        "--bt-request-peer-speed-limit=10M".to_string(),
        "--bt-max-peers=120".to_string(),
        "--bt-tracker-connect-timeout=5".to_string(),
        "--bt-tracker-timeout=5".to_string(),
        "--dht-message-timeout=3".to_string(),
        "--peer-agent=qBittorrent/4.6.5".to_string(),
        "--peer-id-prefix=-qB4650-".to_string(),
        "--enable-mmap=false".to_string(),
        "--disk-cache=16M".to_string(),
        "--dht-entry-point=dht.transmissionbt.com:6881".to_string(),
        "--dht-entry-point6=dht.transmissionbt.com:6881".to_string(),
        format!("--bt-tracker={}", PUBLIC_TRACKERS),
    ];

    if let Some(ref proxy) = config.proxy {
        if !proxy.trim().is_empty() {
            args.push(format!("--all-proxy={}", proxy.trim()));
        }
    }

    if let Some(max_conn) = config.aria2c_max_connections {
        args.push(format!("--max-connection-per-server={}", max_conn));
    }

    args.push(url_or_path.to_string());

    let mut child = Command::new(&binary)
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    let stdout = child.stdout.take().expect("Failed to capture stdout");
    let stderr = child.stderr.take().expect("Failed to capture stderr");
    let child_arc = Arc::new(Mutex::new(child));
    let job_id_clone = job_id.clone();

    let is_cancelled = Arc::new(AtomicBool::new(false));
    let is_cancelled_reader = is_cancelled.clone();
    let is_cancelled_cancel = is_cancelled.clone();

    emit(
        &events,
        AppEvent::DownloadProgress(DownloadProgressEvent {
            id: job_id,
            percent: 0.0,
            speed: Some("Connecting to BitTorrent swarm...".to_string()),
            eta: None,
            file_size: None,
            fragment_index: None,
            fragment_count: None,
        }),
    );

    let events_stdout = events;
    let stdout_handle = std::thread::spawn(move || {
        let reader = BufReader::new(stdout);
        for line in reader.lines().map_while(Result::ok) {
            if is_cancelled_reader.load(Ordering::SeqCst) {
                break;
            }

            let line_trimmed = line.trim();
            if line_trimmed.is_empty() {
                continue;
            }

            if let Some(caps) = ARIA2_LINE_RE.captures(line_trimmed) {
                if is_cancelled_reader.load(Ordering::SeqCst) {
                    break;
                }

                let total_bytes = caps[2].to_string();
                let percent = caps
                    .get(3)
                    .and_then(|m| m.as_str().parse::<f64>().ok())
                    .unwrap_or(0.0);
                let peers = caps
                    .get(4)
                    .and_then(|m| m.as_str().parse::<u32>().ok())
                    .unwrap_or(0);
                let seeds = caps
                    .get(5)
                    .and_then(|m| m.as_str().parse::<u32>().ok())
                    .unwrap_or(0);
                let raw_speed = caps
                    .get(6)
                    .map(|m| m.as_str().to_string())
                    .unwrap_or_else(|| "0B".to_string());
                let eta = caps.get(7).map(|m| m.as_str().to_string());

                let (speed_str, file_size_opt) = if total_bytes == "0B" || total_bytes == "0" {
                    let status = if peers > 0 {
                        format!("Discovering metadata ({} peers)...", peers)
                    } else {
                        "Searching DHT & discovering peers...".to_string()
                    };
                    (status, None)
                } else {
                    let spd = if seeds > 0 || peers > 0 {
                        format!("{}/s ({}s / {}p)", raw_speed, seeds, peers)
                    } else {
                        format!("{}/s", raw_speed)
                    };
                    (spd, Some(total_bytes))
                };

                emit(
                    &events_stdout,
                    AppEvent::DownloadProgress(DownloadProgressEvent {
                        id: job_id_clone.clone(),
                        percent,
                        speed: Some(speed_str),
                        eta,
                        file_size: file_size_opt,
                        fragment_index: None,
                        fragment_count: None,
                    }),
                );
            }
        }
    });

    let stderr_handle = std::thread::spawn(move || {
        let reader = BufReader::new(stderr);
        for _ in reader.lines().map_while(Result::ok) {}
    });

    let cancel_child = child_arc.clone();
    tokio::spawn(async move {
        if cancel_rx.await.is_ok() {
            is_cancelled_cancel.store(true, Ordering::SeqCst);
            if let Ok(mut c) = cancel_child.lock() {
                let _ = c.kill();
            }
        }
    });

    Ok(SpawnedDownload {
        child: child_arc,
        detected_output_path: Arc::new(Mutex::new(None)),
        last_error_line: Arc::new(Mutex::new(None)),
        stdout_handle: Some(stdout_handle),
        stderr_handle: Some(stderr_handle),
    })
}
