<div align="center">
  <img src="public/banner.png" alt="Alluvium" width="100%" />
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

- Download video and audio from YouTube and supported sites via `yt-dlp` (MP4, MKV, WebM, MOV, MP3, M4A, Opus, FLAC, WAV)
- Resolution, codec (H.264, VP9, AV1, HEVC), FPS, and audio bitrate controls
- Built-in BitTorrent and magnet link downloads via `aria2c`
- Start/end video trimming with timeline slider and live FFmpeg progress
- Offline `.srt` subtitle generation from local videos using `whisper.cpp` (`tiny`, `base`, `small`, `medium`, `large-v3` models)
- SponsorBlock segment removal/marking, subtitle embedding or burn-in, chapters, and thumbnail/metadata embedding
- Automatic setup and background update checks for external tools
- Top-bar or left-sidebar navigation, system/light/dark themes, accent colors, and 12 UI languages (`en`, `tr`, `de`, `es`, `fr`, `it`, `ja`, `ko`, `pl`, `pt`, `ru`, `zh`)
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

## Runtime Dependencies

Alluvium automatically detects these tools on your system `PATH` or downloads and manages them in its local binaries directory on first launch. You can also set custom executable paths in **Settings > Binaries**.

| Tool | Required | Purpose |
| :--- | :--- | :--- |
| [yt-dlp](https://github.com/yt-dlp/yt-dlp) | Yes | Media metadata extraction and video/audio downloading |
| [FFmpeg & FFprobe](https://ffmpeg.org/) | Yes | Format merging, audio extraction, video trimming, subtitle burn-in, thumbnail/metadata embedding |
| [aria2c](https://aria2.github.io/) | Yes | BitTorrent / magnet downloads and optional multi-connection HTTP downloads |
| [whisper.cpp](https://github.com/ggerganov/whisper.cpp) | Optional | Offline speech-to-text `.srt` subtitle generation (downloaded only when used; on Linux requires `make` and `gcc`/`g++` to compile) |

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

### Prerequisites

- **Node.js** 20+ and **npm**
- **Rust** stable toolchain ([rustup](https://rustup.rs/))
- **Linux system libraries:**
  ```bash
  # Debian / Ubuntu
  sudo apt install -y libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf build-essential

  # Arch / CachyOS
  sudo pacman -S webkit2gtk-4.1 gtk3 libsoup3 base-devel

  # Fedora
  sudo dnf install webkit2gtk4.1-devel gtk3-devel libappindicator-gtk3-devel librsvg2-devel
  ```
- **Windows:** [Microsoft Visual Studio C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) and WebView2 Runtime (pre-installed on Windows 11)
- **macOS:** Xcode Command Line Tools (`xcode-select --install`)

### Development

```bash
git clone https://github.com/Txostati/Alluvium.git
cd Alluvium
npm install
npm run tauri dev
```

### Release Builds

```bash
# Build native installers for the current OS
npm run tauri build

# Linux release bundles (.deb, .rpm, .pkg.tar.zst, .AppImage, portable tar.gz)
./scripts/package-releases.sh
```

## Tech Stack

- **Shell & Backend:** Tauri v2, Rust (`tokio`, `reqwest`, `rusqlite` with bundled SQLite, `serde`, `regex`, `zip`, `tar`, `flate2`)
- **Frontend:** React 19, TypeScript, Vite, Tailwind CSS, Radix UI, Zustand, i18next, Lucide Icons

## Contributing

Contributions, bug reports, and feature requests are welcome! Feel free to open an [Issue](https://github.com/Txostati/Alluvium/issues) or submit a Pull Request.

## License

Alluvium is licensed under the GNU General Public License v3.0. See [LICENSE](LICENSE).
