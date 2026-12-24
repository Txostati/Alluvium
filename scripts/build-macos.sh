#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="$(grep -m1 '^version = ' "${REPO_ROOT}/src-gtk/Cargo.toml" | sed 's/version = "\(.*\)"/\1/')"
ARCH="$(uname -m)"
BIN_PATH="${REPO_ROOT}/src-gtk/target/release/alluvium-gtk"
ICON_PATH="${REPO_ROOT}/src-gtk/resources/app-icons/icon.icns"

echo "==> Building Alluvium v${VERSION} for macOS (${ARCH})..."
cargo build --release --manifest-path "${REPO_ROOT}/src-gtk/Cargo.toml"

APP_DIR="${REPO_ROOT}/releases/macos/Alluvium.app"
PORTABLE_DIR="${REPO_ROOT}/releases/portable/Alluvium-Portable-macOS"
rm -rf "${APP_DIR}" "${PORTABLE_DIR}"
mkdir -p "${APP_DIR}/Contents/MacOS" "${APP_DIR}/Contents/Resources" "${PORTABLE_DIR}"

cp "${BIN_PATH}" "${APP_DIR}/Contents/MacOS/alluvium"
chmod +x "${APP_DIR}/Contents/MacOS/alluvium"
cp "${ICON_PATH}" "${APP_DIR}/Contents/Resources/AppIcon.icns"

cat > "${APP_DIR}/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>Alluvium</string>
  <key>CFBundleDisplayName</key>
  <string>Alluvium</string>
  <key>CFBundleIdentifier</key>
  <string>com.alluvium.desktop</string>
  <key>CFBundleVersion</key>
  <string>${VERSION}</string>
  <key>CFBundleShortVersionString</key>
  <string>${VERSION}</string>
  <key>CFBundleExecutable</key>
  <string>alluvium</string>
  <key>CFBundleIconFile</key>
  <string>AppIcon</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
EOF

# Portable bundle (.tar.gz)
cp -R "${APP_DIR}" "${PORTABLE_DIR}/"
echo "Alluvium Portable Mode Enabled" > "${PORTABLE_DIR}/Alluvium.app/Contents/MacOS/portable.txt"
tar -czf "${REPO_ROOT}/releases/portable/Alluvium_${VERSION}_macos_${ARCH}_portable.tar.gz" \
  -C "${REPO_ROOT}/releases/portable" "Alluvium-Portable-macOS"

# DMG image when hdiutil is available
if command -v hdiutil >/dev/null 2>&1; then
  DMG_OUT="${REPO_ROOT}/releases/macos/Alluvium_${VERSION}_macos_${ARCH}.dmg"
  rm -f "${DMG_OUT}"
  hdiutil create -volname "Alluvium" -srcfolder "${APP_DIR}" -ov -format UDZO "${DMG_OUT}"
fi

echo "==> Done! macOS artifacts are in ./releases/"
