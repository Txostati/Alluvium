use crate::binary_manager;
use crate::error::AppError;
use crate::state::AppState;
use crate::types::BinaryUpdateInfo;
use futures_util::StreamExt;
use reqwest::Client;
use std::env::consts::{ARCH, OS};
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(serde::Serialize, Clone)]
pub struct DownloadProgress {
    pub id: String,
    pub percent: f64,
    pub status: String,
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
            if marker_txt.exists() || marker_dot.exists() || std::env::var("ALLUVIUM_PORTABLE").is_ok() {
                let data_dir = exe_dir.join("portable_data");
                std::fs::create_dir_all(&data_dir).ok();
                return Some(data_dir);
            }
        }
    }
    None
}

pub fn get_binaries_dir(app: &AppHandle) -> PathBuf {
    let mut path = get_portable_dir().unwrap_or_else(|| {
        app.path()
            .app_local_data_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
    });
    path.push("binaries");
    std::fs::create_dir_all(&path).ok();
    path
}

fn make_executable(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(metadata) = std::fs::metadata(path) {
            let mut perms = metadata.permissions();
            perms.set_mode(0o755);
            std::fs::set_permissions(path, perms).ok();
        }
    }
}

fn find_file_recursive(dir: &Path, target_name: &str) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = find_file_recursive(&path, target_name) {
                return Some(found);
            }
        } else if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if name == target_name {
                return Some(path);
            }
        }
    }
    None
}

pub async fn download_file(
    app: &AppHandle,
    url: &str,
    dest_path: &Path,
    id: &str,
) -> Result<(), AppError> {
    let client = Client::builder()
        .user_agent("Alluvium/0.1.0")
        .connect_timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| AppError::Unknown(e.to_string()))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| AppError::Unknown(format!("Network error downloading {}: {}", id, e)))?;

    if !res.status().is_success() {
        return Err(AppError::Unknown(format!(
            "Failed to download {}: HTTP {}",
            id,
            res.status()
        )));
    }

    let total_size = res.content_length().unwrap_or(0) as f64;
    let mut downloaded = 0.0;
    let mut last_emitted_percent = -1.0;

    let part_path = dest_path.with_extension("part");
    let mut file = File::create(&part_path).map_err(|e| AppError::Unknown(e.to_string()))?;
    let mut stream = res.bytes_stream();

    app.emit(
        "binary-download-progress",
        DownloadProgress {
            id: id.to_string(),
            percent: 0.0,
            status: format!("Downloading {}...", id),
        },
    )
    .ok();

    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| {
            let _ = std::fs::remove_file(&part_path);
            AppError::Unknown(e.to_string())
        })?;
        file.write_all(&chunk).map_err(|e| {
            let _ = std::fs::remove_file(&part_path);
            AppError::Unknown(e.to_string())
        })?;
        downloaded += chunk.len() as f64;

        if total_size > 0.0 {
            let percent = (downloaded / total_size * 100.0).clamp(0.0, 99.9);
            if percent - last_emitted_percent >= 1.0 {
                last_emitted_percent = percent;
                let dl_mb = downloaded / (1024.0 * 1024.0);
                let tot_mb = total_size / (1024.0 * 1024.0);
                app.emit(
                    "binary-download-progress",
                    DownloadProgress {
                        id: id.to_string(),
                        percent,
                        status: format!("Downloading {} ({:.1} / {:.1} MB)", id, dl_mb, tot_mb),
                    },
                )
                .ok();
            }
        }
    }

    file.flush().ok();
    drop(file);
    make_executable(&part_path);

    if dest_path.exists() {
        let _ = std::fs::remove_file(dest_path);
    }
    std::fs::rename(&part_path, dest_path).map_err(|e| AppError::Unknown(e.to_string()))?;

    app.emit(
        "binary-download-progress",
        DownloadProgress {
            id: id.to_string(),
            percent: 100.0,
            status: "Completed".to_string(),
        },
    )
    .ok();

    Ok(())
}

#[tauri::command]
pub async fn download_ytdlp(app: AppHandle) -> Result<String, AppError> {
    let url = match OS {
        "windows" => "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe",
        "macos" => "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp_macos",
        _ => "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp",
    };

    let ext = if OS == "windows" { ".exe" } else { "" };
    let dest = get_binaries_dir(&app).join(format!("yt-dlp{}", ext));

    download_file(&app, url, &dest, "ytdlp").await?;
    Ok(dest.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn download_whisper_cpp(app: AppHandle) -> Result<String, AppError> {
    // Use v1.5.4 on Linux because it includes a pure standalone GNU Makefile
    // that compiles directly with gcc/g++ and make without requiring cmake.
    let url = match (OS, ARCH) {
        ("windows", _) => "https://github.com/ggerganov/whisper.cpp/releases/download/v1.5.4/whisper-bin-x64.zip",
        ("macos", _) => "https://codeload.github.com/ggerganov/whisper.cpp/zip/refs/tags/v1.5.4",
        _ => "https://codeload.github.com/ggerganov/whisper.cpp/zip/refs/tags/v1.5.4",
    };

    let ext = if OS == "windows" { ".exe" } else { "" };
    let dest_dir = get_binaries_dir(&app);
    let zip_dest = dest_dir.join("whisper.zip");
    let extract_dir = dest_dir.join("whisper_tmp");
    let final_bin = dest_dir.join(format!("whisper{}", ext));

    let _ = std::fs::remove_dir_all(&extract_dir);
    std::fs::create_dir_all(&extract_dir).ok();

    download_file(&app, url, &zip_dest, "whisper").await?;

    #[cfg(unix)]
    {
        app.emit(
            "binary-download-progress",
            DownloadProgress {
                id: "whisper".to_string(),
                percent: 95.0,
                status: "Building Whisper.cpp engine...".to_string(),
            },
        )
        .ok();

        let _ = std::process::Command::new("unzip")
            .args(["-o", "-q"])
            .arg(&zip_dest)
            .arg("-d")
            .arg(&extract_dir)
            .output();

        let src_dir = extract_dir.join("whisper.cpp-1.5.4");
        if src_dir.exists() {
            let _ = std::process::Command::new("make")
                .args(["-j4", "main"])
                .current_dir(&src_dir)
                .output();

            let compiled_bin = src_dir.join("main");
            if !compiled_bin.exists() {
                // Fallback: compile directly with gcc and g++ if make failed
                let _ = std::process::Command::new("gcc")
                    .args(["-I.", "-O3", "-DNDEBUG", "-std=c11", "-fPIC", "-pthread", "-c", "ggml.c", "-o", "ggml.o"])
                    .current_dir(&src_dir)
                    .output();
                let _ = std::process::Command::new("g++")
                    .args([
                        "-I.",
                        "-Iexamples",
                        "-O3",
                        "-DNDEBUG",
                        "-std=c++11",
                        "-fPIC",
                        "-pthread",
                        "examples/main/main.cpp",
                        "whisper.cpp",
                        "examples/common.cpp",
                        "ggml.o",
                        "-o",
                        "main",
                        "-lm",
                        "-lpthread",
                    ])
                    .current_dir(&src_dir)
                    .output();
            }

            if compiled_bin.exists() {
                let _ = std::fs::rename(&compiled_bin, &final_bin);
                make_executable(&final_bin);
            }
        }
    }

    #[cfg(windows)]
    {
        let _ = std::process::Command::new("tar")
            .args(["-xf"])
            .arg(&zip_dest)
            .arg("-C")
            .arg(&extract_dir)
            .output();

        if let Some(found) = find_file_recursive(&extract_dir, "main.exe")
            .or_else(|| find_file_recursive(&extract_dir, "whisper-cli.exe"))
        {
            let _ = std::fs::rename(found, &final_bin);
        }
    }

    let _ = std::fs::remove_dir_all(&extract_dir);
    let _ = std::fs::remove_file(&zip_dest);

    if !final_bin.exists() {
        return Err(AppError::Unknown(
            "Failed to build Whisper binary (ensure gcc/g++ and make are installed)".to_string(),
        ));
    }

    app.emit(
        "binary-download-progress",
        DownloadProgress {
            id: "whisper".to_string(),
            percent: 100.0,
            status: "Completed".to_string(),
        },
    )
    .ok();

    Ok(final_bin.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn download_ffmpeg(app: AppHandle) -> Result<String, AppError> {
    let url = match (OS, ARCH) {
        ("windows", _) => "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-gpl.zip",
        ("macos", _) => "https://evermeet.cx/ffmpeg/getrelease/zip",
        (_, "aarch64") => "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-linuxarm64-gpl.tar.xz",
        _ => "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-linux64-gpl.tar.xz",
    };

    let ext = if OS == "windows" { ".exe" } else { "" };
    let dest_dir = get_binaries_dir(&app);
    let archive_name = if OS == "windows" || OS == "macos" {
        "ffmpeg_archive.zip"
    } else {
        "ffmpeg_archive.tar.xz"
    };
    let archive_dest = dest_dir.join(archive_name);
    let extract_dir = dest_dir.join("ffmpeg_tmp");

    let _ = std::fs::remove_dir_all(&extract_dir);
    std::fs::create_dir_all(&extract_dir).ok();

    download_file(&app, url, &archive_dest, "ffmpeg").await?;

    app.emit(
        "binary-download-progress",
        DownloadProgress {
            id: "ffmpeg".to_string(),
            percent: 95.0,
            status: "Extracting FFmpeg & FFprobe...".to_string(),
        },
    )
    .ok();

    if archive_name.ends_with(".tar.xz") {
        let _ = std::process::Command::new("tar")
            .args(["-xJf"])
            .arg(&archive_dest)
            .arg("-C")
            .arg(&extract_dir)
            .output();
    } else if OS == "macos" {
        let _ = std::process::Command::new("unzip")
            .args(["-o", "-q"])
            .arg(&archive_dest)
            .arg("-d")
            .arg(&extract_dir)
            .output();
    } else {
        let status = std::process::Command::new("tar")
            .args(["-xf"])
            .arg(&archive_dest)
            .arg("-C")
            .arg(&extract_dir)
            .status();
        if status.map(|s| !s.success()).unwrap_or(true) {
            let _ = std::process::Command::new("powershell")
                .args([
                    "-Command",
                    &format!(
                        "Expand-Archive -Path '{}' -DestinationPath '{}' -Force",
                        archive_dest.to_string_lossy(),
                        extract_dir.to_string_lossy()
                    ),
                ])
                .output();
        }
    }

    let ffmpeg_name = format!("ffmpeg{}", ext);
    let ffprobe_name = format!("ffprobe{}", ext);
    let target_ffmpeg = dest_dir.join(&ffmpeg_name);
    let target_ffprobe = dest_dir.join(&ffprobe_name);

    if let Some(found_ffmpeg) = find_file_recursive(&extract_dir, &ffmpeg_name) {
        let _ = std::fs::rename(found_ffmpeg, &target_ffmpeg);
        make_executable(&target_ffmpeg);
    }
    if let Some(found_ffprobe) = find_file_recursive(&extract_dir, &ffprobe_name) {
        let _ = std::fs::rename(found_ffprobe, &target_ffprobe);
        make_executable(&target_ffprobe);
    }

    let _ = std::fs::remove_dir_all(&extract_dir);
    let _ = std::fs::remove_file(&archive_dest);

    app.emit(
        "binary-download-progress",
        DownloadProgress {
            id: "ffmpeg".to_string(),
            percent: 100.0,
            status: "Completed".to_string(),
        },
    )
    .ok();

    Ok(target_ffmpeg.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn download_whisper_model(app: AppHandle, model: String) -> Result<String, AppError> {
    let filename = format!("ggml-{}.bin", model);
    let url = format!(
        "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/{}",
        filename
    );

    let dest_dir = get_binaries_dir(&app);
    let dest_path = dest_dir.join(&filename);

    if dest_path.exists() {
        return Ok(dest_path.to_string_lossy().to_string());
    }

    download_file(&app, &url, &dest_path, &format!("model-{}", model)).await?;

    Ok(dest_path.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn download_aria2c(app: AppHandle) -> Result<String, AppError> {
    let url = match OS {
        "windows" => "https://github.com/aria2/aria2/releases/download/release-1.37.0/aria2-1.37.0-win-64bit-build1.zip",
        "macos" => "https://github.com/aria2/aria2/releases/download/release-1.37.0/aria2-1.37.0-osx-darwin.tar.bz2",
        _ => "https://github.com/q3aql/aria2-static-builds/releases/download/v1.37.0/aria2-1.37.0-linux-gnu-64bit-build1.tar.bz2",
    };

    let ext = if OS == "windows" { ".exe" } else { "" };
    let dest_dir = get_binaries_dir(&app);
    let archive_name = if OS == "windows" {
        "aria2.zip"
    } else {
        "aria2.tar.bz2"
    };
    let archive_path = dest_dir.join(archive_name);
    let extract_dir = dest_dir.join("aria2_tmp");

    let _ = std::fs::remove_dir_all(&extract_dir);
    std::fs::create_dir_all(&extract_dir).ok();

    download_file(&app, url, &archive_path, "aria2c").await?;

    #[cfg(unix)]
    {
        let _ = std::process::Command::new("tar")
            .arg("-xjf")
            .arg(&archive_path)
            .arg("-C")
            .arg(&extract_dir)
            .output();
    }

    #[cfg(windows)]
    {
        let status = std::process::Command::new("tar")
            .args(["-xf"])
            .arg(&archive_path)
            .arg("-C")
            .arg(&extract_dir)
            .status();
        if status.map(|s| !s.success()).unwrap_or(true) {
            let _ = std::process::Command::new("powershell")
                .args([
                    "-Command",
                    &format!(
                        "Expand-Archive -Path '{}' -DestinationPath '{}' -Force",
                        archive_path.to_string_lossy(),
                        extract_dir.to_string_lossy()
                    ),
                ])
                .output();
        }
    }

    let bin_name = format!("aria2c{}", ext);
    let final_bin = dest_dir.join(&bin_name);
    if let Some(found) = find_file_recursive(&extract_dir, &bin_name) {
        let _ = std::fs::rename(found, &final_bin);
        make_executable(&final_bin);
    }

    let _ = std::fs::remove_dir_all(&extract_dir);
    let _ = std::fs::remove_file(&archive_path);
    Ok(final_bin.to_string_lossy().to_string())
}

// ─── Remote Update Checking ────────────────────────────────────────────────────

fn parse_version_numbers(ver: &str) -> Vec<u32> {
    let cleaned = ver.trim().trim_start_matches(['v', 'V', 'n', 'N']);
    cleaned
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse::<u32>().ok())
        .collect()
}

fn is_version_newer(current: &str, latest: &str) -> bool {
    let cur_parts = parse_version_numbers(current);
    let lat_parts = parse_version_numbers(latest);
    if cur_parts.is_empty() || lat_parts.is_empty() {
        return current.trim() != latest.trim();
    }
    lat_parts > cur_parts
}

async fn fetch_latest_github_tag(repo: &str) -> Option<String> {
    let client = Client::builder()
        .user_agent("Alluvium/0.1.0")
        .timeout(Duration::from_secs(6))
        .build()
        .ok()?;

    // Method 1: Follow GitHub /releases/latest redirect (fast, no API rate limit)
    let release_url = format!("https://github.com/{}/releases/latest", repo);
    if let Ok(resp) = client.head(&release_url).send().await {
        let final_path = resp.url().path();
        if let Some(pos) = final_path.find("/releases/tag/") {
            let tag = &final_path[pos + "/releases/tag/".len()..];
            if !tag.is_empty() {
                return Some(tag.trim_start_matches("release-").to_string());
            }
        }
    }

    // Method 2: GitHub Releases REST API fallback
    let api_url = format!("https://api.github.com/repos/{}/releases/latest", repo);
    if let Ok(resp) = client.get(&api_url).send().await {
        if let Ok(json) = resp.json::<serde_json::Value>().await {
            if let Some(tag) = json.get("tag_name").and_then(|v| v.as_str()) {
                return Some(tag.trim_start_matches("release-").to_string());
            }
        }
    }

    None
}

#[tauri::command]
pub async fn check_binary_updates(
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<Vec<BinaryUpdateInfo>, AppError> {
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

    let local_dir = get_binaries_dir(&app);
    let versions = tokio::task::spawn_blocking(move || {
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
    .map_err(|e| AppError::Unknown(e.to_string()))?;

    let latest_ytdlp = fetch_latest_github_tag("yt-dlp/yt-dlp").await;
    let ytdlp_update = match (&versions.ytdlp, &latest_ytdlp) {
        (Some(cur), Some(lat)) => is_version_newer(cur, lat),
        _ => false,
    };

    let mut results = Vec::new();

    // 1. yt-dlp (Required core video engine)
    results.push(BinaryUpdateInfo {
        id: "ytdlp".to_string(),
        name: "yt-dlp".to_string(),
        current_version: versions.ytdlp.clone(),
        latest_version: latest_ytdlp,
        update_available: ytdlp_update,
        is_missing: versions.ytdlp.is_none(),
        is_required: true,
    });

    // 2. FFmpeg & FFprobe (Required core media processor)
    let ffmpeg_installed = versions.ffmpeg.is_some() && versions.ffprobe.is_some();
    results.push(BinaryUpdateInfo {
        id: "ffmpeg".to_string(),
        name: "FFmpeg".to_string(),
        current_version: if ffmpeg_installed { versions.ffmpeg.clone() } else { None },
        latest_version: None,
        update_available: false,
        is_missing: !ffmpeg_installed,
        is_required: true,
    });

    // 3. aria2c (Required for torrents & high-speed multi-connection downloads)
    results.push(BinaryUpdateInfo {
        id: "aria2c".to_string(),
        name: "aria2c".to_string(),
        current_version: versions.aria2c.clone(),
        latest_version: Some("1.37.0".to_string()),
        update_available: versions
            .aria2c
            .as_deref()
            .map(|cur| is_version_newer(cur, "1.37.0"))
            .unwrap_or(false),
        is_missing: versions.aria2c.is_none(),
        is_required: true,
    });

    // 4. Whisper.cpp (Optional local AI subtitle generator)
    results.push(BinaryUpdateInfo {
        id: "whisper".to_string(),
        name: "Whisper.cpp".to_string(),
        current_version: versions.whisper.clone(),
        latest_version: Some("v1.5.4".to_string()),
        update_available: false,
        is_missing: versions.whisper.is_none(),
        is_required: false,
    });

    Ok(results)
}
