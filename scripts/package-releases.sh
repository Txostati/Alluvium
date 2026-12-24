#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="$(grep -m1 '^version = ' "${REPO_ROOT}/src-gtk/Cargo.toml" | sed 's/version = "\(.*\)"/\1/')"
RELEASE_DIR="${REPO_ROOT}/releases"
BIN_PATH="${REPO_ROOT}/src-gtk/target/release/alluvium-gtk"
ICONS_DIR="${REPO_ROOT}/src-gtk/resources/app-icons"

echo "==> Building Alluvium v${VERSION} (Rust + GTK4/Libadwaita)..."
cargo build --release --manifest-path "${REPO_ROOT}/src-gtk/Cargo.toml"

echo "==> Packaging Alluvium v${VERSION} release artifacts into ${RELEASE_DIR}..."

rm -rf "${RELEASE_DIR}"
mkdir -p \
  "${RELEASE_DIR}/binary" \
  "${RELEASE_DIR}/appimage" \
  "${RELEASE_DIR}/portable/Alluvium-Portable-Linux-x64"

# 1. Standalone Binary
cp "${BIN_PATH}" "${RELEASE_DIR}/binary/alluvium-${VERSION}-linux-x86_64"
chmod +x "${RELEASE_DIR}/binary/alluvium-${VERSION}-linux-x86_64"

# 2. Debian / Ubuntu (.deb) when dpkg-deb is available
if command -v dpkg-deb >/dev/null 2>&1; then
  echo "==> Building Debian / Ubuntu package (.deb)..."
  mkdir -p "${RELEASE_DIR}/ubuntu-debian"
  DEB_TMP="$(mktemp -d)"
  DEB_ROOT="${DEB_TMP}/alluvium_${VERSION}_amd64"
  mkdir -p \
    "${DEB_ROOT}/DEBIAN" \
    "${DEB_ROOT}/usr/bin" \
    "${DEB_ROOT}/usr/share/applications" \
    "${DEB_ROOT}/usr/share/icons/hicolor/32x32/apps" \
    "${DEB_ROOT}/usr/share/icons/hicolor/64x64/apps" \
    "${DEB_ROOT}/usr/share/icons/hicolor/128x128/apps" \
    "${DEB_ROOT}/usr/share/icons/hicolor/256x256/apps" \
    "${DEB_ROOT}/usr/share/icons/hicolor/512x512/apps"

  install -m755 "${BIN_PATH}" "${DEB_ROOT}/usr/bin/alluvium"
  install -m644 "${REPO_ROOT}/alluvium.desktop" "${DEB_ROOT}/usr/share/applications/alluvium.desktop"
  install -m644 "${ICONS_DIR}/32x32.png" "${DEB_ROOT}/usr/share/icons/hicolor/32x32/apps/alluvium.png"
  install -m644 "${ICONS_DIR}/64x64.png" "${DEB_ROOT}/usr/share/icons/hicolor/64x64/apps/alluvium.png"
  install -m644 "${ICONS_DIR}/128x128.png" "${DEB_ROOT}/usr/share/icons/hicolor/128x128/apps/alluvium.png"
  install -m644 "${ICONS_DIR}/128x128@2x.png" "${DEB_ROOT}/usr/share/icons/hicolor/256x256/apps/alluvium.png"
  install -m644 "${ICONS_DIR}/icon.png" "${DEB_ROOT}/usr/share/icons/hicolor/512x512/apps/alluvium.png"

  cat > "${DEB_ROOT}/DEBIAN/control" <<EOF
Package: alluvium
Version: ${VERSION}
Section: net
Priority: optional
Architecture: amd64
Depends: libgtk-4-1 (>= 4.14), libadwaita-1-0 (>= 1.7), hicolor-icon-theme
Maintainer: Txostati
Description: Cross-platform media downloader, BitTorrent client, and local subtitle generator
EOF

  dpkg-deb --build --root-owner-group "${DEB_ROOT}" "${RELEASE_DIR}/ubuntu-debian/Alluvium_${VERSION}_amd64.deb"
  rm -rf "${DEB_TMP}"
fi

# 3. CachyOS / Arch Linux (.pkg.tar.zst) when makepkg is available
if command -v makepkg >/dev/null 2>&1; then
  echo "==> Building CachyOS / Arch Linux package (.pkg.tar.zst)..."
  mkdir -p "${RELEASE_DIR}/cachyos-arch"
  (
    cd "${REPO_ROOT}/packaging/cachyos"
    rm -f ./*.pkg.tar.zst
    makepkg -f --nodeps
  )
  PKG_SRC="$(find "${REPO_ROOT}/packaging/cachyos" -maxdepth 1 -name "*.pkg.tar.zst" | head -n 1 || true)"
  if [ -n "${PKG_SRC}" ] && [ -f "${PKG_SRC}" ]; then
    cp "${PKG_SRC}" "${RELEASE_DIR}/cachyos-arch/alluvium-${VERSION}-1-x86_64.pkg.tar.zst"
    cp "${REPO_ROOT}/packaging/cachyos/PKGBUILD" "${RELEASE_DIR}/cachyos-arch/PKGBUILD"
  fi
fi

# 4. Linux .AppImage (FUSE-free universal single-file AppImage)
echo "==> Building Alluvium_${VERSION}_amd64.AppImage..."
APPDIR_TMP="$(mktemp -d)"
APPDIR="${APPDIR_TMP}/Alluvium.AppDir"
mkdir -p "${APPDIR}/usr/bin" "${APPDIR}/usr/share/icons/hicolor/128x128/apps" "${APPDIR}/usr/share/applications"

cp "${BIN_PATH}" "${APPDIR}/usr/bin/alluvium"
chmod +x "${APPDIR}/usr/bin/alluvium"
cp "${ICONS_DIR}/128x128.png" "${APPDIR}/alluvium.png"
cp "${ICONS_DIR}/128x128.png" "${APPDIR}/.DirIcon"
cp "${ICONS_DIR}/128x128.png" "${APPDIR}/usr/share/icons/hicolor/128x128/apps/alluvium.png"

cp "${REPO_ROOT}/alluvium.desktop" "${APPDIR}/alluvium.desktop"
echo "X-AppImage-Version=${VERSION}" >> "${APPDIR}/alluvium.desktop"
cp "${APPDIR}/alluvium.desktop" "${APPDIR}/usr/share/applications/alluvium.desktop"

cat > "${APPDIR}/AppRun" <<'EOF'
#!/usr/bin/env bash
HERE="$(dirname "$(readlink -f "${0}")")"
export PATH="${HERE}/usr/bin:${PATH}"
exec "${HERE}/usr/bin/alluvium" "$@"
EOF
chmod +x "${APPDIR}/AppRun"

PAYLOAD_TAR="${APPDIR_TMP}/payload.tar.gz"
tar -czf "${PAYLOAD_TAR}" -C "${APPDIR}" .

APPIMAGE_OUT="${RELEASE_DIR}/appimage/Alluvium_${VERSION}_amd64.AppImage"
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
chmod +x "${APPIMAGE_OUT}"
rm -rf "${APPDIR_TMP}"

# 5. Portable Linux Bundle (.tar.gz and unpacked folder)
echo "==> Building Portable Linux Bundle..."
PORTABLE_DIR="${RELEASE_DIR}/portable/Alluvium-Portable-Linux-x64"
cp "${BIN_PATH}" "${PORTABLE_DIR}/alluvium"
chmod +x "${PORTABLE_DIR}/alluvium"
cp "${ICONS_DIR}/128x128.png" "${PORTABLE_DIR}/icon.png"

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
chmod +x "${PORTABLE_DIR}/run-alluvium.sh"

tar -czf "${RELEASE_DIR}/portable/Alluvium_${VERSION}_linux_x64_portable.tar.gz" \
  -C "${RELEASE_DIR}/portable" Alluvium-Portable-Linux-x64

echo "==> Generating SHA256SUMS.txt..."
(
  cd "${RELEASE_DIR}"
  find . -maxdepth 2 -type f ! -name "SHA256SUMS.txt" -exec sha256sum {} + | sort -k 2 > SHA256SUMS.txt
)

echo "==> All release artifacts generated successfully in ${RELEASE_DIR}!"
