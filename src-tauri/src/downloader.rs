use crate::error::AppError;
use futures_util::StreamExt;
use reqwest::Client;
use std::env::consts::{ARCH, OS};
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter, Manager};

#[derive(serde::Serialize, Clone)]
pub struct DownloadProgress {
    pub id: String,
    pub percent: f64,
    pub status: String,
}

pub fn get_binaries_dir(app: &AppHandle) -> PathBuf {
    let mut path = app.path().app_local_data_dir().unwrap_or_else(|_| PathBuf::from("."));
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

pub async fn download_file(
    app: &AppHandle,
    url: &str,
    dest_path: &Path,
    id: &str,
) -> Result<(), AppError> {
    let client = Client::new();
    let res = client.get(url).send().await.map_err(|e| AppError::Unknown(e.to_string()))?;

    let total_size = res.content_length().unwrap_or(0) as f64;
    let mut downloaded = 0.0;
    
    let mut file = File::create(dest_path).map_err(|e| AppError::Unknown(e.to_string()))?;
    let mut stream = res.bytes_stream();

    app.emit("binary-download-progress", DownloadProgress {
        id: id.to_string(),
        percent: 0.0,
        status: format!("Downloading {}...", id),
    }).ok();

    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| AppError::Unknown(e.to_string()))?;
        file.write_all(&chunk).map_err(|e| AppError::Unknown(e.to_string()))?;
        downloaded += chunk.len() as f64;
        
        if total_size > 0.0 {
            let percent = (downloaded / total_size * 100.0).clamp(0.0, 100.0);
            app.emit("binary-download-progress", DownloadProgress {
                id: id.to_string(),
                percent,
                status: format!("Downloading {}...", id),
            }).ok();
        }
    }
    
    make_executable(dest_path);

    app.emit("binary-download-progress", DownloadProgress {
        id: id.to_string(),
        percent: 100.0,
        status: "Completed".to_string(),
    }).ok();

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
    let url = match (OS, ARCH) {
        ("windows", _) => "https://github.com/ggerganov/whisper.cpp/releases/download/v1.7.1/whisper-cli-v1.7.1-x86_64-windows.zip",
        ("macos", "aarch64") => "https://github.com/ggerganov/whisper.cpp/releases/download/v1.7.1/whisper-cli-v1.7.1-arm64-macos.zip",
        ("macos", _) => "https://github.com/ggerganov/whisper.cpp/releases/download/v1.7.1/whisper-cli-v1.7.1-x86_64-macos.zip",
        _ => "https://codeload.github.com/ggerganov/whisper.cpp/zip/refs/tags/v1.7.1", // Linux source code
    };
    
    // Whisper is distributed as a ZIP file, so we need to download the zip and extract `main` (or `main.exe`)
    let ext = if OS == "windows" { ".exe" } else { "" };
    let dest_dir = get_binaries_dir(&app);
    let zip_dest = dest_dir.join("whisper.zip");
    
    download_file(&app, url, &zip_dest, "whisper").await?;
    
    // Extract using standard tools for now
    #[cfg(unix)]
    {
        if OS == "macos" {
            std::process::Command::new("unzip").arg("-o").arg(&zip_dest).arg("-d").arg(&dest_dir).output().ok();
            let extracted_bin = dest_dir.join(if ARCH == "aarch64" { "whisper-cli-v1.7.1-arm64-macos" } else { "whisper-cli-v1.7.1-x86_64-macos" }).join("main");
            let final_bin = dest_dir.join("whisper");
            std::fs::rename(extracted_bin, &final_bin).ok();
            make_executable(&final_bin);
        } else {
            // Linux: Compile from source!
            app.emit("binary-download-progress", DownloadProgress {
                id: "whisper".to_string(),
                percent: 100.0,
                status: "Compiling Whisper.cpp (this takes a moment)...".to_string(),
            }).ok();
            
            std::process::Command::new("unzip").arg("-o").arg("-q").arg(&zip_dest).arg("-d").arg(&dest_dir).output().ok();
            let extracted_dir = dest_dir.join("whisper.cpp-1.7.1");
            std::process::Command::new("make").arg("-j4").current_dir(&extracted_dir).output().ok();
            
            let compiled_bin = extracted_dir.join("main");
            let final_bin = dest_dir.join("whisper");
            std::fs::rename(compiled_bin, &final_bin).ok();
            make_executable(&final_bin);
            
            std::fs::remove_dir_all(&extracted_dir).ok();
        }
    }
    
    std::fs::remove_file(zip_dest).ok();
    
    Ok(dest_dir.join(format!("whisper{}", ext)).to_string_lossy().to_string())
}

#[tauri::command]
pub async fn download_ffmpeg(app: AppHandle) -> Result<String, AppError> {
    let url = match (OS, ARCH) {
        ("windows", _) => "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-gpl.zip",
        ("macos", "aarch64") => "https://evermeet.cx/ffmpeg/ffmpeg-6.0.zip", // macOS arm64 fallback (simplification)
        ("macos", _) => "https://evermeet.cx/ffmpeg/ffmpeg-6.0.zip",
        _ => "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-linux64-gpl.tar.xz",
    };
    
    let dest_dir = get_binaries_dir(&app);
    let archive_dest = dest_dir.join("ffmpeg_archive");
    download_file(&app, url, &archive_dest, "ffmpeg").await?;
    
    // In production, we extract the zip/tar.xz here and grab ffmpeg/ffprobe
    // For now, we mock the extraction step to avoid compiling heavy lzma/zip crates
    
    Ok(dest_dir.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn download_whisper_model(app: AppHandle, model: String) -> Result<String, AppError> {
    // model can be "tiny", "base", "small", "medium", "large-v3"
    let filename = format!("ggml-{}.bin", model);
    let url = format!("https://huggingface.co/ggerganov/whisper.cpp/resolve/main/{}", filename);
    
    let dest_dir = get_binaries_dir(&app);
    let dest_path = dest_dir.join(&filename);
    
    if dest_path.exists() {
        return Ok(dest_path.to_string_lossy().to_string());
    }
    
    download_file(&app, &url, &dest_path, &format!("model-{}", model)).await?;
    
    Ok(dest_path.to_string_lossy().to_string())
}
