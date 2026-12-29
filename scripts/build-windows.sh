#!/usr/bin/env bash
# Package self-contained Alluvium (Rust + GTK4/Libadwaita) Windows Portable (.zip) and NSIS Setup (.exe)
# Intended to run inside MSYS2 UCRT64 shell on Windows.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="$(grep -m1 '^version = ' "${REPO_ROOT}/src-gtk/Cargo.toml" | sed 's/version = "\(.*\)"/\1/')"
MINGW="${MINGW_PREFIX:-/ucrt64}"
BIN_PATH="${REPO_ROOT}/src-gtk/target/release/alluvium-gtk.exe"
ICON_PATH="${REPO_ROOT}/src-gtk/resources/app-icons/icon.ico"

echo "==> Building Alluvium v${VERSION} for Windows (MSYS2 ${MINGW})..."
cargo build --release --manifest-path "${REPO_ROOT}/src-gtk/Cargo.toml"

BUNDLE_DIR="${REPO_ROOT}/releases/windows/Alluvium-Bundle"
OUT_DIR="${REPO_ROOT}/releases/windows"
rm -rf "${BUNDLE_DIR}"
mkdir -p \
  "${BUNDLE_DIR}/lib/gdk-pixbuf-2.0/2.10.0/loaders" \
  "${BUNDLE_DIR}/lib/gio/modules" \
  "${BUNDLE_DIR}/share/glib-2.0/schemas" \
  "${BUNDLE_DIR}/share/icons" \
  "${OUT_DIR}"

cp "${BIN_PATH}" "${BUNDLE_DIR}/Alluvium.exe"

# Copy GTK/GLib helper executables
for helper in gdbus.exe gspawn-win64-helper.exe gspawn-win64-helper-console.exe; do
  if [ -f "${MINGW}/bin/${helper}" ]; then
    cp "${MINGW}/bin/${helper}" "${BUNDLE_DIR}/"
  fi
done

# Copy GdkPixbuf loaders & GIO modules
if [ -d "${MINGW}/lib/gdk-pixbuf-2.0/2.10.0/loaders" ]; then
  cp "${MINGW}/lib/gdk-pixbuf-2.0/2.10.0/loaders"/*.dll "${BUNDLE_DIR}/lib/gdk-pixbuf-2.0/2.10.0/loaders/" 2>/dev/null || true
fi
if [ -d "${MINGW}/lib/gio/modules" ]; then
  cp "${MINGW}/lib/gio/modules"/*.dll "${BUNDLE_DIR}/lib/gio/modules/" 2>/dev/null || true
fi

# Generate relative loaders.cache inside the bundle
if ls "${BUNDLE_DIR}/lib/gdk-pixbuf-2.0/2.10.0/loaders"/*.dll >/dev/null 2>&1; then
  (
    cd "${BUNDLE_DIR}"
    "${MINGW}/bin/gdk-pixbuf-query-loaders.exe" lib/gdk-pixbuf-2.0/2.10.0/loaders/*.dll \
      > lib/gdk-pixbuf-2.0/2.10.0/loaders.cache
  )
fi

# Copy GLib schemas and compile them
if [ -d "${MINGW}/share/glib-2.0/schemas" ]; then
  cp "${MINGW}/share/glib-2.0/schemas"/*.xml "${BUNDLE_DIR}/share/glib-2.0/schemas/" 2>/dev/null || true
  cp "${MINGW}/share/glib-2.0/schemas"/*.override "${BUNDLE_DIR}/share/glib-2.0/schemas/" 2>/dev/null || true
  "${MINGW}/bin/glib-compile-schemas.exe" "${BUNDLE_DIR}/share/glib-2.0/schemas"
fi

# Copy hicolor and Adwaita icon themes
for theme in hicolor Adwaita; do
  if [ -d "${MINGW}/share/icons/${theme}" ]; then
    cp -R "${MINGW}/share/icons/${theme}" "${BUNDLE_DIR}/share/icons/${theme}"
  fi
done

# Copy gtk-4.0 / fontconfig data if present
if [ -d "${MINGW}/share/gtk-4.0" ]; then
  cp -R "${MINGW}/share/gtk-4.0" "${BUNDLE_DIR}/share/gtk-4.0"
fi
if [ -d "${MINGW}/etc/fonts" ]; then
  mkdir -p "${BUNDLE_DIR}/etc"
  cp -R "${MINGW}/etc/fonts" "${BUNDLE_DIR}/etc/fonts"
fi

# Recursively copy every required MSYS2 UCRT64 DLL using POSIX ldd
echo "==> Collecting required MSYS2 (${MINGW}) runtime DLLs..."
declare -A SEEN_FILES=()
declare -a QUEUE=()

while IFS= read -r -d '' f; do
  QUEUE+=("$f")
done < <(find "${BUNDLE_DIR}" -type f \( -iname "*.exe" -o -iname "*.dll" \) -print0)

COPIED_COUNT=0
idx=0
while [ "${idx}" -lt "${#QUEUE[@]}" ]; do
  cur="${QUEUE[${idx}]}"
  idx=$((idx + 1))
  if [ -n "${SEEN_FILES[${cur}]+x}" ]; then
    continue
  fi
  SEEN_FILES["${cur}"]=1

  while IFS= read -r dll_path; do
    [ -z "${dll_path}" ] && continue
    [ -f "${dll_path}" ] || continue
    base="$(basename "${dll_path}")"
    dest="${BUNDLE_DIR}/${base}"
    if [ ! -f "${dest}" ]; then
      cp "${dll_path}" "${dest}"
      QUEUE+=("${dest}")
      COPIED_COUNT=$((COPIED_COUNT + 1))
    fi
  done < <(ldd "${cur}" 2>/dev/null | awk -v prefix="${MINGW}/bin/" '$3 ~ ("^" prefix) { print $3 }')
done

echo "==> Collected ${COPIED_COUNT} runtime DLLs from ${MINGW}/bin."
if [ "${COPIED_COUNT}" -lt 15 ]; then
  echo "ERROR: Too few DLLs collected (${COPIED_COUNT}) — check ldd / MINGW_PREFIX!" >&2
  exit 1
fi

# 1. Build NSIS Installer (.exe) WITHOUT portable.txt
if command -v makensis >/dev/null 2>&1; then
  echo "==> Building NSIS Installer (Alluvium-${VERSION}-windows-x64-setup.exe)..."
  NSI_FILE="${OUT_DIR}/installer.nsi"
  WIN_BUNDLE="$(cygpath -w "${BUNDLE_DIR}")"
  WIN_ICON="$(cygpath -w "${ICON_PATH}")"
  WIN_OUT="$(cygpath -w "${OUT_DIR}/Alluvium-${VERSION}-windows-x64-setup.exe")"
  cat > "${NSI_FILE}" <<EOF
!include "MUI2.nsh"
Name "Alluvium ${VERSION}"
OutFile "${WIN_OUT}"
InstallDir "\$LOCALAPPDATA\\Alluvium"
InstallDirRegKey HKCU "Software\\Alluvium" "Install_Dir"
RequestExecutionLevel user
SetCompressor /SOLID lzma

!define MUI_ICON "${WIN_ICON}"
!define MUI_UNICON "${WIN_ICON}"
!define MUI_ABORTWARNING

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "\$INSTDIR\\Alluvium.exe"
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Section "Alluvium" SecMain
  SetOutPath "\$INSTDIR"
  File /r "${WIN_BUNDLE}\\*.*"
  WriteRegStr HKCU "Software\\Alluvium" "Install_Dir" "\$INSTDIR"
  WriteRegStr HKCU "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Alluvium" "DisplayName" "Alluvium"
  WriteRegStr HKCU "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Alluvium" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Alluvium" "Publisher" "Txostati"
  WriteRegStr HKCU "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Alluvium" "DisplayIcon" "\$INSTDIR\\Alluvium.exe"
  WriteRegStr HKCU "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Alluvium" "UninstallString" '"\$INSTDIR\\Uninstall.exe"'
  WriteUninstaller "\$INSTDIR\\Uninstall.exe"
  CreateDirectory "\$SMPROGRAMS\\Alluvium"
  CreateShortcut "\$SMPROGRAMS\\Alluvium\\Alluvium.lnk" "\$INSTDIR\\Alluvium.exe"
  CreateShortcut "\$SMPROGRAMS\\Alluvium\\Uninstall Alluvium.lnk" "\$INSTDIR\\Uninstall.exe"
  CreateShortcut "\$DESKTOP\\Alluvium.lnk" "\$INSTDIR\\Alluvium.exe"
SectionEnd

Section "Uninstall"
  Delete "\$DESKTOP\\Alluvium.lnk"
  RMDir /r "\$SMPROGRAMS\\Alluvium"
  RMDir /r "\$INSTDIR"
  DeleteRegKey HKCU "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Alluvium"
  DeleteRegKey HKCU "Software\\Alluvium"
SectionEnd
EOF
  makensis "${NSI_FILE}"
  rm -f "${NSI_FILE}"
fi

# 2. Build Portable ZIP WITH portable.txt
echo "==> Building Windows Portable ZIP (Alluvium-${VERSION}-windows-x64.zip)..."
PORTABLE_STAGE="${OUT_DIR}/Alluvium-Portable-Windows-x64"
rm -rf "${PORTABLE_STAGE}"
cp -R "${BUNDLE_DIR}" "${PORTABLE_STAGE}"
cat > "${PORTABLE_STAGE}/portable.txt" <<'EOF'
Alluvium Portable Mode is enabled.
All settings, download history (history.db), and managed binaries (yt-dlp, ffmpeg, ffprobe, aria2c, whisper)
are stored locally inside the .\portable_data\ folder next to Alluvium.exe.
EOF

WIN_PORTABLE_SRC="$(cygpath -w "${PORTABLE_STAGE}")"
WIN_ZIP_OUT="$(cygpath -w "${OUT_DIR}/Alluvium-${VERSION}-windows-x64.zip")"
rm -f "${OUT_DIR}/Alluvium-${VERSION}-windows-x64.zip"
powershell.exe -NoProfile -Command "Compress-Archive -Path '${WIN_PORTABLE_SRC}\\*' -DestinationPath '${WIN_ZIP_OUT}' -Force"

rm -rf "${BUNDLE_DIR}" "${PORTABLE_STAGE}"
echo "==> Done! Windows release artifacts:"
ls -lh "${OUT_DIR}"
