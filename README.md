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
- Native GTK4 + Libadwaita interface with desktop-aware window controls, top-bar or left-sidebar navigation, system/light/dark themes, accent colors, and 12 UI languages (`en`, `tr`, `de`, `es`, `fr`, `it`, `ja`, `ko`, `pl`, `pt`, `ru`, `zh`)
- Portable mode for running self-contained from any folder

## Download

Grab the latest build from the [Releases](https://github.com/Txostati/Alluvium/releases) page.

| Platform | Format | Install / Run |
| :--- | :--- | :--- |
| Arch / CachyOS | `.pkg.tar.zst` | `sudo pacman -U alluvium-0.2.0-1-x86_64.pkg.tar.zst` |
| Debian / Ubuntu | `.deb` | `sudo apt install ./Alluvium_0.2.0_amd64.deb` |
| Linux (Universal) | `.AppImage` | `chmod +x Alluvium_0.2.0_amd64.AppImage && ./Alluvium_0.2.0_amd64.AppImage` |
| Linux (Portable) | `.tar.gz` | Extract archive and run `./run-alluvium.sh` |
| Windows (Portable) | `.zip` | Extract archive and run `Alluvium.exe` |
| macOS | `.dmg` / portable `.tar.gz` | Open `.dmg` and drag Alluvium to Applications |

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

- **Rust** stable toolchain 1.80+ ([rustup](https://rustup.rs/))
- **GTK4** (≥ 4.14) and **Libadwaita** (≥ 1.7) development libraries (includes `glib-compile-resources` & `pkg-config`):
  ```bash
  # Arch / CachyOS
  sudo pacman -S gtk4 libadwaita base-devel pkgconf

  # Fedora
  sudo dnf install gtk4-devel libadwaita-devel pkgconf-pkg-config gcc

  # Debian / Ubuntu
  sudo apt install -y libgtk-4-dev libadwaita-1-dev build-essential pkg-config
  ```
- **macOS:** Homebrew GTK4 & Libadwaita (`brew install gtk4 libadwaita pkg-config`) and Xcode Command Line Tools
- **Windows:** [MSYS2](https://www.msys2.org/) (`UCRT64`) with `mingw-w64-ucrt-x86_64-gtk4`, `mingw-w64-ucrt-x86_64-libadwaita`, and `mingw-w64-ucrt-x86_64-pkgconf`

### Development

```bash
git clone https://github.com/Txostati/Alluvium.git
cd Alluvium
cargo run --manifest-path src-gtk/Cargo.toml
```

### Release Builds

```bash
# Build native release binary
cargo build --release --manifest-path src-gtk/Cargo.toml

# Package Linux release bundles (.pkg.tar.zst, .deb, .AppImage, portable .tar.gz, standalone binary)
./scripts/package-releases.sh
```

## Tech Stack

- **Language & UI:** Pure Rust, GTK4, Libadwaita, embedded Lucide symbolic icons
- **Core & Runtime:** `tokio`, `reqwest`, `rusqlite` (bundled SQLite), `serde` / `serde_json`, `regex`, `chrono`, `thiserror`

## Contributing

Contributions, bug reports, and feature requests are welcome! Feel free to open an [Issue](https://github.com/Txostati/Alluvium/issues) or submit a Pull Request.

## License

Alluvium is licensed under the GNU General Public License v3.0. See [LICENSE](LICENSE).
