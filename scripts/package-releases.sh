#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="$(grep -m1 '^version = ' "${REPO_ROOT}/src-gtk/Cargo.toml" | sed 's/version = "\(.*\)"/\1/')"
RELEASE_DIR="${REPO_ROOT}/releases"
BIN_PATH="${REPO_ROOT}/src-gtk/target/release/alluvium-gtk"
ICONS_DIR="${REPO_ROOT}/src-gtk/resources/app-icons"

echo "==> Building Alluvium v${VERSION} (Rust + GTK4/Libadwaita)..."
cargo build --release --manifest-path "${REPO_ROOT}/src-gtk/Cargo.toml"

echo "==> Packaging Alluvium v${VERSION} Linux release artifacts into ${RELEASE_DIR}..."
mkdir -p "${RELEASE_DIR}"

# 1. Arch / CachyOS (.pkg.tar.zst) when makepkg is available
if command -v makepkg >/dev/null 2>&1; then
  echo "==> Building Alluvium-${VERSION}-linux-x86_64.pkg.tar.zst..."
  (
    cd "${REPO_ROOT}/packaging/cachyos"
    rm -rf pkg src ./*.pkg.tar.zst
    makepkg -f --nodeps
  )
  PKG_SRC="$(find "${REPO_ROOT}/packaging/cachyos" -maxdepth 1 -name "*.pkg.tar.zst" | head -n 1 || true)"
  if [ -n "${PKG_SRC}" ] && [ -f "${PKG_SRC}" ]; then
    cp "${PKG_SRC}" "${RELEASE_DIR}/Alluvium-${VERSION}-linux-x86_64.pkg.tar.zst"
  fi
  rm -rf "${REPO_ROOT}/packaging/cachyos/pkg" "${REPO_ROOT}/packaging/cachyos/src" "${REPO_ROOT}/packaging/cachyos"/*.pkg.tar.zst
fi

# 2. Debian / Ubuntu (.deb via standard ar + tar — works on any Linux distro)
echo "==> Building Alluvium-${VERSION}-linux-amd64.deb..."
DEB_TMP="$(mktemp -d)"
DATA_DIR="${DEB_TMP}/data"
CTRL_DIR="${DEB_TMP}/control"
mkdir -p \
  "${DATA_DIR}/usr/bin" \
  "${DATA_DIR}/usr/share/applications" \
  "${DATA_DIR}/usr/share/pixmaps" \
  "${DATA_DIR}/usr/share/icons/hicolor/32x32/apps" \
  "${DATA_DIR}/usr/share/icons/hicolor/64x64/apps" \
  "${DATA_DIR}/usr/share/icons/hicolor/128x128/apps" \
  "${DATA_DIR}/usr/share/icons/hicolor/256x256/apps" \
  "${DATA_DIR}/usr/share/icons/hicolor/512x512/apps" \
  "${CTRL_DIR}"

install -m755 "${BIN_PATH}" "${DATA_DIR}/usr/bin/alluvium"
install -m644 "${REPO_ROOT}/alluvium.desktop" "${DATA_DIR}/usr/share/applications/alluvium.desktop"
install -m644 "${ICONS_DIR}/32x32.png" "${DATA_DIR}/usr/share/icons/hicolor/32x32/apps/alluvium.png"
install -m644 "${ICONS_DIR}/64x64.png" "${DATA_DIR}/usr/share/icons/hicolor/64x64/apps/alluvium.png"
install -m644 "${ICONS_DIR}/128x128.png" "${DATA_DIR}/usr/share/icons/hicolor/128x128/apps/alluvium.png"
install -m644 "${ICONS_DIR}/128x128@2x.png" "${DATA_DIR}/usr/share/icons/hicolor/256x256/apps/alluvium.png"
install -m644 "${ICONS_DIR}/icon.png" "${DATA_DIR}/usr/share/icons/hicolor/512x512/apps/alluvium.png"
install -m644 "${ICONS_DIR}/128x128.png" "${DATA_DIR}/usr/share/pixmaps/alluvium.png"

INSTALLED_SIZE="$(du -sk "${DATA_DIR}" | awk '{print $1}')"
cat > "${CTRL_DIR}/control" <<EOF
Package: alluvium
Version: ${VERSION}
Section: net
Priority: optional
Architecture: amd64
Installed-Size: ${INSTALLED_SIZE}
Depends: libgtk-4-1 (>= 4.14), libadwaita-1-0 (>= 1.7), hicolor-icon-theme
Maintainer: Txostati <txostati@users.noreply.github.com>
Homepage: https://github.com/Txostati/Alluvium
Description: Cross-platform media downloader, BitTorrent client, and local subtitle generator
 Native GTK4 + Libadwaita media downloader powered by yt-dlp, FFmpeg, aria2c, and whisper.cpp.
EOF

cat > "${CTRL_DIR}/postinst" <<'EOF'
#!/bin/sh
set -e
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database -q /usr/share/applications || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
fi
EOF
chmod 755 "${CTRL_DIR}/postinst"
cp "${CTRL_DIR}/postinst" "${CTRL_DIR}/postrm"
chmod 755 "${CTRL_DIR}/postrm"

(
  cd "${DATA_DIR}"
  find usr -type f | sort | xargs md5sum > "${CTRL_DIR}/md5sums"
)

printf '2.0\n' > "${DEB_TMP}/debian-binary"
tar --owner=0 --group=0 -czf "${DEB_TMP}/control.tar.gz" -C "${CTRL_DIR}" ./control ./md5sums ./postinst ./postrm
tar --owner=0 --group=0 -cJf "${DEB_TMP}/data.tar.xz" -C "${DATA_DIR}" ./usr
rm -f "${RELEASE_DIR}/Alluvium-${VERSION}-linux-amd64.deb"
(
  cd "${DEB_TMP}"
  ar rcsD "${RELEASE_DIR}/Alluvium-${VERSION}-linux-amd64.deb" debian-binary control.tar.gz data.tar.xz
)
rm -rf "${DEB_TMP}"

# 3. Linux .AppImage (FUSE-free universal single-file AppImage)
echo "==> Building Alluvium-${VERSION}-linux-x86_64.AppImage..."
APPDIR_TMP="$(mktemp -d)"
APPDIR="${APPDIR_TMP}/Alluvium.AppDir"
mkdir -p "${APPDIR}/usr/bin" "${APPDIR}/usr/share/icons/hicolor/128x128/apps" "${APPDIR}/usr/share/applications"

install -m755 "${BIN_PATH}" "${APPDIR}/usr/bin/alluvium"
install -m644 "${ICONS_DIR}/128x128.png" "${APPDIR}/alluvium.png"
install -m644 "${ICONS_DIR}/128x128.png" "${APPDIR}/.DirIcon"
install -m644 "${ICONS_DIR}/128x128.png" "${APPDIR}/usr/share/icons/hicolor/128x128/apps/alluvium.png"

cp "${REPO_ROOT}/alluvium.desktop" "${APPDIR}/alluvium.desktop"
echo "X-AppImage-Version=${VERSION}" >> "${APPDIR}/alluvium.desktop"
cp "${APPDIR}/alluvium.desktop" "${APPDIR}/usr/share/applications/alluvium.desktop"

cat > "${APPDIR}/AppRun" <<'EOF'
#!/usr/bin/env bash
HERE="$(dirname "$(readlink -f "${0}")")"
export PATH="${HERE}/usr/bin:${PATH}"
exec "${HERE}/usr/bin/alluvium" "$@"
EOF
chmod 755 "${APPDIR}/AppRun"

PAYLOAD_TAR="${APPDIR_TMP}/payload.tar.gz"
tar -czf "${PAYLOAD_TAR}" -C "${APPDIR}" .

APPIMAGE_OUT="${RELEASE_DIR}/Alluvium-${VERSION}-linux-x86_64.AppImage"
cat > "${APPIMAGE_OUT}" <<EOF
#!/usr/bin/env bash
set -e
APPIMAGE_VERSION="${VERSION}"
EOF
cat >> "${APPIMAGE_OUT}" <<'EOF'
SELF="$(readlink -f "$0")"

case "${1:-}" in
  --appimage-version)
    echo "Alluvium AppImage v${APPIMAGE_VERSION}"
    exit 0
    ;;
  --appimage-help)
    echo "Alluvium AppImage options:"
    echo "  --appimage-extract           Extract AppDir contents to ./squashfs-root"
    echo "  --appimage-extract-and-run   Extract and run Alluvium without FUSE"
    echo "  --appimage-version           Print AppImage version"
    exit 0
    ;;
  --appimage-extract)
    mkdir -p ./squashfs-root
    ARCHIVE_LINE="$(awk '/^__APPIMAGE_PAYLOAD_BELOW__$/ {print NR + 1; exit 0; }' "${SELF}")"
    tail -n +"${ARCHIVE_LINE}" "${SELF}" | tar -xz -C ./squashfs-root
    echo "Extracted to ./squashfs-root"
    exit 0
    ;;
  --appimage-extract-and-run)
    shift
    ;;
esac

CACHE_DIR="${XDG_CACHE_HOME:-$HOME/.cache}/alluvium-appimage-${APPIMAGE_VERSION}"
if [ ! -x "${CACHE_DIR}/AppRun" ]; then
  mkdir -p "${CACHE_DIR}"
  ARCHIVE_LINE="$(awk '/^__APPIMAGE_PAYLOAD_BELOW__$/ {print NR + 1; exit 0; }' "${SELF}")"
  tail -n +"${ARCHIVE_LINE}" "${SELF}" | tar -xz -C "${CACHE_DIR}"
fi
exec "${CACHE_DIR}/AppRun" "$@"
__APPIMAGE_PAYLOAD_BELOW__
EOF
cat "${PAYLOAD_TAR}" >> "${APPIMAGE_OUT}"
chmod 755 "${APPIMAGE_OUT}"
rm -rf "${APPDIR_TMP}"

# 4. Portable Linux Bundle (.tar.gz)
echo "==> Building Alluvium-${VERSION}-linux-x64-portable.tar.gz..."
PORT_TMP="$(mktemp -d)"
PORTABLE_DIR="${PORT_TMP}/Alluvium-Portable-Linux-x64"
mkdir -p "${PORTABLE_DIR}"
install -m755 "${BIN_PATH}" "${PORTABLE_DIR}/alluvium"
install -m644 "${ICONS_DIR}/128x128.png" "${PORTABLE_DIR}/icon.png"

cat > "${PORTABLE_DIR}/portable.txt" <<'EOF'
Alluvium Portable Mode is enabled.
All settings, download history (history.db), and managed binaries (yt-dlp, ffmpeg, ffprobe, aria2c, whisper)
are stored locally inside the ./portable_data/ folder next to this executable.
EOF

cat > "${PORTABLE_DIR}/run-alluvium.sh" <<'EOF'
#!/usr/bin/env bash
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export ALLUVIUM_PORTABLE=1
export ALLUVIUM_PORTABLE_DIR="${DIR}/portable_data"
exec "${DIR}/alluvium" "$@"
EOF
chmod 755 "${PORTABLE_DIR}/run-alluvium.sh"

tar -czf "${RELEASE_DIR}/Alluvium-${VERSION}-linux-x64-portable.tar.gz" \
  -C "${PORT_TMP}" Alluvium-Portable-Linux-x64
rm -rf "${PORT_TMP}"

echo "==> Generating SHA256SUMS.txt..."
(
  cd "${RELEASE_DIR}"
  rm -f SHA256SUMS.txt
  sha256sum Alluvium-"${VERSION}"-* | sort -k 2 > SHA256SUMS.txt
)

echo "==> Linux release artifacts generated in ${RELEASE_DIR}!"
ls -lh "${RELEASE_DIR}"
