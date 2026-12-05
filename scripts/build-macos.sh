#!/usr/bin/env bash
set -euo pipefail
VERSION="0.1.0"

echo "==> Building Alluvium v${VERSION} for macOS (.dmg, .app, and Portable .tar.gz)..."
npm run build
npx tauri build

mkdir -p releases/macos releases/portable/Alluvium-Portable-macOS

find src-tauri/target/release/bundle/dmg -name "*.dmg" -exec cp {} releases/macos/ \; 2>/dev/null || true
if [ -d "src-tauri/target/release/bundle/macos/Alluvium.app" ]; then
  cp -R "src-tauri/target/release/bundle/macos/Alluvium.app" "releases/portable/Alluvium-Portable-macOS/"
  echo "Alluvium Portable Mode Enabled" > "releases/portable/Alluvium-Portable-macOS/Alluvium.app/Contents/MacOS/portable.txt"
  tar -czf "releases/portable/Alluvium_${VERSION}_macos_portable.tar.gz" -C "releases/portable" "Alluvium-Portable-macOS"
fi

echo "==> Done! macOS DMG and Portable bundle are in ./releases/"
