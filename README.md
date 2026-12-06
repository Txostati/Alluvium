# Alluvium

Desktop media downloader, BitTorrent client, and local subtitle generator built with Tauri, Rust, and React.

## Features

- Video and audio downloads via `yt-dlp` (MP4, MKV, WebM, MOV, MP3, M4A, Opus, FLAC, WAV) with resolution, codec, FPS, and bitrate selection
- BitTorrent and magnet link downloads via `aria2c`
- Interactive start/end video trimming with FFmpeg progress tracking
- Local offline `.srt` subtitle generation using `whisper.cpp`
- SponsorBlock segment removal/marking, subtitle embedding/burn-in, chapters, thumbnails, and metadata
- Automatic setup and updates for `yt-dlp`, `ffmpeg`, `ffprobe`, `aria2c`, and `whisper.cpp`
- Horizontal top-bar or vertical sidebar layout, light/dark/system theme, and 12 UI languages
- Portable mode (stores settings, history, and binaries next to the executable)

## Installation

Download packages for Linux, Windows, and macOS from the [Releases](https://github.com/Txostati/Alluvium/releases) page.

### Linux

- **Arch / CachyOS:** `sudo pacman -U alluvium-0.1.0-1-x86_64.pkg.tar.zst`
- **Debian / Ubuntu:** `sudo apt install ./Alluvium_0.1.0_amd64.deb`
- **Fedora / openSUSE:** `sudo dnf install ./Alluvium-0.1.0-1.x86_64.rpm`
- **AppImage:** `chmod +x Alluvium_0.1.0_amd64.AppImage && ./Alluvium_0.1.0_amd64.AppImage`

### Windows

- Run `Alluvium_0.1.0_x64-setup.exe` or `Alluvium_0.1.0_x64_en-US.msi`, or extract the portable `.zip`.

### macOS

- Open `Alluvium_0.1.0_aarch64.dmg` (Apple Silicon) or `Alluvium_0.1.0_x64.dmg` (Intel) and drag Alluvium to Applications.

## Portable Mode

Create an empty `portable.txt` (or `.portable`) file next to the executable, or run with `ALLUVIUM_PORTABLE=1`. Settings, `history.db`, managed binaries, and downloads will be kept inside `portable_data/` in the same directory.

## Building from Source

Requires Node.js 20+ and Rust (stable).

Linux system libraries:
- Debian/Ubuntu: `sudo apt install -y libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf`
- Arch/CachyOS: `sudo pacman -S webkit2gtk-4.1 gtk3 libsoup3 base-devel`

```bash
git clone https://github.com/Txostati/Alluvium.git
cd Alluvium
npm install
npm run tauri dev
```

To build release binaries:

```bash
npm run tauri build
# Linux packages (.deb, .rpm, .pkg.tar.zst, .AppImage, portable tar.gz):
./scripts/package-releases.sh
```

## License

GNU General Public License v3.0. See [LICENSE](LICENSE).
