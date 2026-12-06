<div align="center">
  <img src="public/logo.png" alt="Alluvium" width="96" />
  <h1>Alluvium</h1>
  <p>Cross-platform media downloader, BitTorrent client, and local subtitle generator.</p>
  <p>
    <a href="https://github.com/Txostati/Alluvium/releases">
      <img src="https://img.shields.io/github/v/release/Txostati/Alluvium?include_prereleases" alt="Release" />
    </a>
    <a href="LICENSE">
      <img src="https://img.shields.io/badge/license-GPL--3.0-blue" alt="GPL-3.0 License" />
    </a>
    <img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-lightgrey" alt="Platforms" />
  </p>
</div>

---

## Features

- Download video and audio from YouTube and 1,000+ supported sites via `yt-dlp` (MP4, MKV, WebM, MOV, MP3, M4A, Opus, FLAC, WAV)
- Resolution, codec (H.264, VP9, AV1, HEVC), FPS, and audio bitrate controls
- Built-in BitTorrent and magnet link downloads via `aria2c`
- Start/end video trimming with timeline slider and live FFmpeg progress
- Offline `.srt` subtitle generation from local videos using `whisper.cpp`
- SponsorBlock segment removal/marking, subtitle embedding or burn-in, chapters, and thumbnail/metadata embedding
- Automatic setup and background update checks for `yt-dlp`, `ffmpeg`, `ffprobe`, `aria2c`, and `whisper.cpp`
- Top-bar or left-sidebar navigation, system/light/dark themes, accent colors, and 12 UI languages
- Portable mode for running self-contained from any folder

## Download

Grab the latest build from the [Releases](https://github.com/Txostati/Alluvium/releases) page.

| Platform | Format | Install / Run |
| :--- | :--- | :--- |
| Arch / CachyOS | `.pkg.tar.zst` | `sudo pacman -U alluvium-0.1.0-1-x86_64.pkg.tar.zst` |
| Debian / Ubuntu | `.deb` | `sudo apt install ./Alluvium_0.1.0_amd64.deb` |
| Fedora / openSUSE | `.rpm` | `sudo dnf install ./Alluvium-0.1.0-1.x86_64.rpm` |
| Linux (Universal) | `.AppImage` | `chmod +x Alluvium_0.1.0_amd64.AppImage && ./Alluvium_0.1.0_amd64.AppImage` |
| Windows | `.exe` / `.msi` / portable `.zip` | Run installer or extract the portable archive |
| macOS | `.dmg` (Apple Silicon & Intel) | Open `.dmg` and drag Alluvium to Applications |

## Portable Mode

Create an empty file named `portable.txt` (or `.portable`) next to the executable, or start the app with `ALLUVIUM_PORTABLE=1`. Everything stays inside a local `portable_data/` folder:

```text
Alluvium/
├── alluvium            # or Alluvium.exe
├── portable.txt
└── portable_data/
    ├── settings.json
    ├── history.db
    ├── binaries/
    └── downloads/
```

## Building from Source

Requires Node.js 20+ and Rust (stable).

On Linux, install the WebKitGTK and GTK dependencies first:

```bash
# Debian / Ubuntu
sudo apt install -y libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf

# Arch / CachyOS
sudo pacman -S webkit2gtk-4.1 gtk3 libsoup3 base-devel
```

Run in development mode:

```bash
git clone https://github.com/Txostati/Alluvium.git
cd Alluvium
npm install
npm run tauri dev
```

Build release packages:

```bash
npm run tauri build

# Linux release bundles (.deb, .rpm, .pkg.tar.zst, .AppImage, portable tar.gz)
./scripts/package-releases.sh
```

## License

Alluvium is licensed under the GNU General Public License v3.0. See [LICENSE](LICENSE).
