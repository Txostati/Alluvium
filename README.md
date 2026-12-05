<div align="center">
  <img src="public/logo.png" alt="Alluvium Logo" width="110" />

  <h1>Alluvium</h1>
  <p><strong>A fast, compact, cross-platform media downloader, BitTorrent client, and offline AI subtitle generator.</strong></p>

  <p>
    <a href="https://github.com/CanerTos/Alluvium/releases">
      <img src="https://img.shields.io/github/v/release/CanerTos/Alluvium?include_prereleases&style=flat-square&color=2563eb" alt="Latest Release" />
    </a>
    <a href="https://github.com/CanerTos/Alluvium/releases">
      <img src="https://img.shields.io/github/downloads/CanerTos/Alluvium/total?style=flat-square&color=0ea5e9" alt="Downloads" />
    </a>
    <img src="https://img.shields.io/badge/Tauri-v2-24C8DB?style=flat-square&logo=tauri&logoColor=white" alt="Tauri v2" />
    <img src="https://img.shields.io/badge/React-19-61DAFB?style=flat-square&logo=react&logoColor=black" alt="React 19" />
    <img src="https://img.shields.io/badge/Rust-Backend-DEA584?style=flat-square&logo=rust&logoColor=black" alt="Rust" />
    <img src="https://img.shields.io/badge/Platforms-Windows%20%7C%20macOS%20%7C%20Linux-475569?style=flat-square" alt="Platforms" />
  </p>

  <p>
    <a href="#-features">Features</a> •
    <a href="#-installation">Installation</a> •
    <a href="#-portable-mode">Portable Mode</a> •
    <a href="#-building-from-source">Build from Source</a> •
    <a href="#-tech-stack">Tech Stack</a>
  </p>
</div>

---

<!-- Optional: Add a screenshot of Alluvium here -->
<!--
<div align="center">
  <img src="docs/screenshot.png" alt="Alluvium Screenshot" width="760" />
</div>
-->

## ✨ Features

- **Universal Video & Audio Downloading** — Powered by `yt-dlp`, supporting YouTube, Instagram, Twitter/X, TikTok, Twitch, Reddit, Vimeo, SoundCloud, and 1,000+ other sites with granular control over container (`MP4`, `MKV`, `WebM`, `MOV`), resolution (up to 4K/8K), codec (`H.264`, `VP9`, `AV1`, `HEVC`), FPS, and audio extraction (`MP3`, `M4A`, `Opus`, `FLAC`, `WAV`).
- **Built-In BitTorrent & Magnet Support** — Paste magnet links or select `.torrent` files directly in the download dialog. Powered by `aria2c` with DHT, PEX, and LPD enabled, live peer/seed counters, and instant cancellation.
- **Interactive Video Trimming** — Cut and download only the exact segment you need using a dual-thumb timeline range slider with quick presets and real-time FFmpeg progress tracking.
- **Offline Local AI Subtitle Generator** — Transcribe any local video file into `.srt` subtitles completely offline using `Whisper.cpp` (`tiny`, `base`, `small`, `medium`, and `large-v3` models with automatic language detection).
- **SponsorBlock, Subtitles & Metadata** — Automatically remove or mark sponsored segments, download/embed/burn-in subtitles, and embed metadata, chapters, and thumbnails into your files.
- **Zero-Config Dependency Manager** — Automatically downloads, extracts, and manages `yt-dlp`, `FFmpeg`, `FFprobe`, `aria2c`, and `Whisper.cpp` out of the box. On startup, Alluvium quietly checks for updates and shows a non-intrusive bottom notification when a newer version is available.
- **Sleek, Compact Design** — Inspired by modern Libadwaita apps like Parabolic and Varia (`800 × 580` default window), featuring fluid progress animations, System/Dark/Light themes, 6 accent colors, and **12 languages** (`EN`, `TR`, `DE`, `ES`, `FR`, `IT`, `JA`, `KO`, `PL`, `PT`, `RU`, `ZH`).
- **True Portable Mode** — Run Alluvium from a USB drive or any folder with all settings, history, and managed binaries kept self-contained.

---

## 📦 Installation

Download the latest installer or package for your platform from the **[Releases page](https://github.com/CanerTos/Alluvium/releases)**.

### 🐧 Linux

| Distribution / Format | Install / Run |
| :--- | :--- |
| **CachyOS / Arch Linux** (`.pkg.tar.zst`) | `sudo pacman -U alluvium-0.1.0-1-x86_64.pkg.tar.zst` |
| **Ubuntu / Debian** (`.deb`) | `sudo apt install ./Alluvium_0.1.0_amd64.deb` |
| **Fedora / RHEL / openSUSE** (`.rpm`) | `sudo dnf install ./Alluvium-0.1.0-1.x86_64.rpm` |
| **Universal AppImage** (`.AppImage`) | `chmod +x Alluvium_0.1.0_amd64.AppImage && ./Alluvium_0.1.0_amd64.AppImage` |

### 🪟 Windows

- Download and run **`Alluvium_0.1.0_x64-setup.exe`** (NSIS installer) or **`Alluvium_0.1.0_x64_en-US.msi`**.
- Or use the **Windows Portable `.zip`** archive without installing.

### 🍎 macOS

- Download **`Alluvium_0.1.0_aarch64.dmg`** (Apple Silicon) or **`Alluvium_0.1.0_x64.dmg`** (Intel) and drag **Alluvium** into your `Applications` folder.

---

## 🎒 Portable Mode

Alluvium supports a self-contained **Portable Mode** on Windows, macOS, and Linux.

Place an empty file named `portable.txt` (or `.portable`) in the same folder as the Alluvium executable—or launch with `ALLUVIUM_PORTABLE=1`:

```text
Alluvium-Portable/
├── alluvium          # (or Alluvium.exe)
├── portable.txt
└── portable_data/    # Created automatically on launch
    ├── settings.json
    ├── history.db
    ├── binaries/     # Auto-managed yt-dlp, ffmpeg, ffprobe, aria2c, whisper
    └── downloads/    # Default download folder in portable mode
```

---

## 🛠️ Building from Source

### Prerequisites

- **Node.js** (v20+ LTS) & **npm**
- **Rust** (stable toolchain via [rustup](https://rustup.rs/))
- **Linux only (Debian/Ubuntu):**
  ```bash
  sudo apt update && sudo apt install -y libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf
  ```
- **Linux only (Arch/CachyOS):**
  ```bash
  sudo pacman -S webkit2gtk-4.1 gtk3 libsoup3 base-devel
  ```

### Development

```bash
git clone https://github.com/CanerTos/Alluvium.git
cd Alluvium
npm install
npm run tauri dev
```

### Production Build & Packaging

```bash
# Build native Tauri installers for your current OS
npm run tauri build

# Linux: Package .deb, .rpm, CachyOS .pkg.tar.zst, .AppImage, and Portable .tar.gz into ./releases
./scripts/package-releases.sh
```

---

## ⚙️ Tech Stack

- **Desktop Framework:** [Tauri v2](https://v2.tauri.app/) (Rust backend + native WebView)
- **Frontend:** [React 19](https://react.dev/), TypeScript, [Tailwind CSS](https://tailwindcss.com/), [Radix UI](https://www.radix-ui.com/), [Zustand](https://zustand-demo.pmnd.rs/), [i18next](https://www.i18next.com/)
- **Database:** Embedded SQLite (`rusqlite`) for download history
- **Media & AI Engines:** [yt-dlp](https://github.com/yt-dlp/yt-dlp), [FFmpeg](https://ffmpeg.org/), [aria2](https://aria2.github.io/), [whisper.cpp](https://github.com/ggerganov/whisper.cpp)

---

## 🤝 Contributing

Contributions, bug reports, and feature requests are welcome! Feel free to open an [Issue](https://github.com/CanerTos/Alluvium/issues) or submit a Pull Request.

## 📄 License

Distributed under the **MIT License**. See `LICENSE` for more information.
