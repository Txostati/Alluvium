#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="$(grep -m1 '^version = ' "${REPO_ROOT}/src-gtk/Cargo.toml" | sed 's/version = "\(.*\)"/\1/')"
RAW_ARCH="$(uname -m)"
if [ "${RAW_ARCH}" = "arm64" ] || [ "${RAW_ARCH}" = "aarch64" ]; then
  ARCH_LABEL="aarch64"
else
  ARCH_LABEL="x64"
fi

BREW_PREFIX="$(brew --prefix)"
BIN_PATH="${REPO_ROOT}/src-gtk/target/release/alluvium-gtk"
ICON_PATH="${REPO_ROOT}/src-gtk/resources/app-icons/icon.icns"

echo "==> Building Alluvium v${VERSION} for macOS (${ARCH_LABEL}, Homebrew=${BREW_PREFIX})..."
cargo build --release --manifest-path "${REPO_ROOT}/src-gtk/Cargo.toml"

APP_DIR="${REPO_ROOT}/releases/macos/Alluvium.app"
FRAMEWORKS="${APP_DIR}/Contents/Frameworks"
RESOURCES="${APP_DIR}/Contents/Resources"
MACOS_DIR="${APP_DIR}/Contents/MacOS"

rm -rf "${APP_DIR}"
mkdir -p \
  "${MACOS_DIR}" \
  "${FRAMEWORKS}" \
  "${RESOURCES}/share/glib-2.0/schemas" \
  "${RESOURCES}/share/icons" \
  "${RESOURCES}/lib/gdk-pixbuf-2.0/2.10.0/loaders" \
  "${RESOURCES}/lib/gio/modules"

cp "${BIN_PATH}" "${MACOS_DIR}/alluvium-bin"
chmod 755 "${MACOS_DIR}/alluvium-bin"
cp "${ICON_PATH}" "${RESOURCES}/AppIcon.icns"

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
  <key>LSMinimumSystemVersion</key>
  <string>13.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
EOF

# Copy GdkPixbuf loaders & GIO modules
GDK_LOADERS_SRC="${BREW_PREFIX}/lib/gdk-pixbuf-2.0/2.10.0/loaders"
if [ -d "${GDK_LOADERS_SRC}" ]; then
  cp -L "${GDK_LOADERS_SRC}"/*.so "${RESOURCES}/lib/gdk-pixbuf-2.0/2.10.0/loaders/" 2>/dev/null || true
fi
GIO_MODS_SRC="${BREW_PREFIX}/lib/gio/modules"
if [ -d "${GIO_MODS_SRC}" ]; then
  cp -L "${GIO_MODS_SRC}"/*.so "${RESOURCES}/lib/gio/modules/" 2>/dev/null || true
fi

# Copy GLib schemas and compile gschemas.compiled
if [ -d "${BREW_PREFIX}/share/glib-2.0/schemas" ]; then
  cp -L "${BREW_PREFIX}/share/glib-2.0/schemas"/*.xml "${RESOURCES}/share/glib-2.0/schemas/" 2>/dev/null || true
  cp -L "${BREW_PREFIX}/share/glib-2.0/schemas"/*.override "${RESOURCES}/share/glib-2.0/schemas/" 2>/dev/null || true
  glib-compile-schemas "${RESOURCES}/share/glib-2.0/schemas"
fi

# Copy hicolor and Adwaita icon themes
for theme in hicolor Adwaita; do
  if [ -d "${BREW_PREFIX}/share/icons/${theme}" ]; then
    cp -RL "${BREW_PREFIX}/share/icons/${theme}" "${RESOURCES}/share/icons/${theme}"
  fi
done

# Bundle all non-system dylibs recursively and rewrite install names cleanly using Python
echo "==> Bundling Homebrew dylibs into ${FRAMEWORKS}..."
python3 - "${MACOS_DIR}/alluvium-bin" "${FRAMEWORKS}" "${RESOURCES}/lib" "${BREW_PREFIX}" <<'PY'
import os, shutil, subprocess, sys

main_bin, fw_dir, res_lib_dir, brew_prefix = sys.argv[1:5]

def otool_id(path):
    out = subprocess.check_output(["otool", "-D", path], text=True)
    lines = [l.strip() for l in out.splitlines()[1:] if l.strip()]
    return lines[0] if lines else None

def otool_deps(path):
    self_id = otool_id(path)
    out = subprocess.check_output(["otool", "-L", path], text=True)
    deps = []
    for line in out.splitlines()[1:]:
        dep = line.strip().split(" (", 1)[0]
        if dep and dep != self_id:
            deps.append(dep)
    return deps

def is_system(dep):
    return (
        dep.startswith("/usr/lib/")
        or dep.startswith("/System/")
        or dep.startswith("@executable_path/")
    )

def resolve_dep(dep, src_path):
    if dep.startswith("@loader_path/"):
        rel = dep[len("@loader_path/"):]
        cand = os.path.normpath(os.path.join(os.path.dirname(os.path.realpath(src_path)), rel))
        if os.path.exists(cand):
            return cand
        cand2 = os.path.join(brew_prefix, "lib", os.path.basename(rel))
        if os.path.exists(cand2):
            return cand2
        return None
    if dep.startswith("@rpath/"):
        rel = dep[len("@rpath/"):]
        for base_dir in (os.path.dirname(os.path.realpath(src_path)), os.path.join(brew_prefix, "lib")):
            cand = os.path.normpath(os.path.join(base_dir, rel))
            if os.path.exists(cand):
                return cand
        return None
    if os.path.exists(dep):
        return dep
    cand = os.path.join(brew_prefix, "lib", os.path.basename(dep))
    if os.path.exists(cand):
        return cand
    return None

# Map: bundled_path -> original_source_path (for resolving @loader_path)
queue = [(main_bin, main_bin)]
for dp, _, fns in os.walk(res_lib_dir):
    for fn in fns:
        if fn.endswith(".so") or fn.endswith(".dylib"):
            p = os.path.join(dp, fn)
            # original location in brew
            rel = os.path.relpath(p, res_lib_dir)
            orig = os.path.join(brew_prefix, "lib", rel)
            queue.append((p, orig if os.path.exists(orig) else p))

processed = set()
bundled_libs = {}  # basename -> dest_path
all_macho = []

while queue:
    cur_path, orig_src = queue.pop(0)
    if cur_path in processed:
        continue
    processed.add(cur_path)
    all_macho.append((cur_path, orig_src))

    os.chmod(cur_path, os.stat(cur_path).st_mode | 0o200)
    for dep in otool_deps(cur_path):
        if is_system(dep):
            continue
        base = os.path.basename(dep)
        if base == os.path.basename(cur_path):
            continue
        resolved = resolve_dep(dep, orig_src)
        if not resolved:
            print(f"WARNING: could not resolve {dep} from {cur_path}", file=sys.stderr)
            continue
        dest = os.path.join(fw_dir, base)
        if base not in bundled_libs:
            shutil.copy2(os.path.realpath(resolved), dest)
            os.chmod(dest, 0o755)
            bundled_libs[base] = dest
            queue.append((dest, resolved))

print(f"Bundled {len(bundled_libs)} dylibs into Frameworks.")

# Add rpath to main binary
subprocess.run(
    ["install_name_tool", "-add_rpath", "@executable_path/../Frameworks", main_bin],
    check=False,
)

# Rewrite IDs and dependency paths for every Mach-O binary/dylib/module
for cur_path, _ in all_macho:
    base = os.path.basename(cur_path)
    if cur_path != main_bin:
        subprocess.run(
            ["install_name_tool", "-id", f"@rpath/{base}", cur_path],
            check=True,
        )
    for dep in otool_deps(cur_path):
        if is_system(dep):
            continue
        dep_base = os.path.basename(dep)
        if dep_base == base:
            continue
        if dep_base in bundled_libs:
            subprocess.run(
                ["install_name_tool", "-change", dep, f"@rpath/{dep_base}", cur_path],
                check=True,
            )

# Verify zero lingering Homebrew references (both LC_ID_DYLIB and LC_LOAD_DYLIB)
leaks = []
for cur_path, _ in all_macho:
    cid = otool_id(cur_path)
    if cid and ("/opt/homebrew" in cid or "/usr/local/" in cid):
        leaks.append((cur_path, f"ID={cid}"))
    for dep in otool_deps(cur_path):
        if "/opt/homebrew" in dep or "/usr/local/" in dep:
            leaks.append((cur_path, dep))
if leaks:
    print("ERROR: Unresolved Homebrew references remain:", file=sys.stderr)
    for p, d in leaks[:20]:
        print(f"  {p} -> {d}", file=sys.stderr)
    sys.exit(1)
print("Verified: 0 external Homebrew dylib references remain.")
PY

# Generate relocatable GdkPixbuf loaders cache template
LOADERS_DIR="${RESOURCES}/lib/gdk-pixbuf-2.0/2.10.0/loaders"
CACHE_TEMPLATE="${RESOURCES}/lib/gdk-pixbuf-2.0/2.10.0/loaders.cache.in"
if ls "${LOADERS_DIR}"/*.so >/dev/null 2>&1; then
  GDK_PIXBUF_MODULEDIR="${LOADERS_DIR}" gdk-pixbuf-query-loaders "${LOADERS_DIR}"/*.so \
    | sed "s|${RESOURCES}|@RES@|g" > "${CACHE_TEMPLATE}"
fi

# Launcher script setting relocatable runtime env vars
cat > "${MACOS_DIR}/alluvium" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
DIR="$(cd "$(dirname "$0")" && pwd)"
RES="$(cd "${DIR}/../Resources" && pwd)"

CACHE_IN="${RES}/lib/gdk-pixbuf-2.0/2.10.0/loaders.cache.in"
if [ -f "${CACHE_IN}" ]; then
  CACHE_FILE="${TMPDIR:-/tmp}/alluvium-gdk-pixbuf-loaders.cache"
  sed "s|@RES@|${RES}|g" "${CACHE_IN}" > "${CACHE_FILE}"
  export GDK_PIXBUF_MODULE_FILE="${CACHE_FILE}"
fi

export GDK_PIXBUF_MODULEDIR="${RES}/lib/gdk-pixbuf-2.0/2.10.0/loaders"
export GSETTINGS_SCHEMA_DIR="${RES}/share/glib-2.0/schemas"
export XDG_DATA_DIRS="${RES}/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
export GTK_EXE_PREFIX="${RES}"
export GTK_DATA_PREFIX="${RES}"
export GIO_EXTRA_MODULES="${RES}/lib/gio/modules"
exec "${DIR}/alluvium-bin" "$@"
EOF
chmod 755 "${MACOS_DIR}/alluvium"

# Ad-hoc code sign all dylibs, modules, binary, and the .app bundle (required on Apple Silicon)
echo "==> Ad-hoc signing Alluvium.app..."
find "${FRAMEWORKS}" -type f -name "*.dylib" -exec codesign --force --sign - {} \;
find "${RESOURCES}/lib" -type f \( -name "*.so" -o -name "*.dylib" \) -exec codesign --force --sign - {} \;
codesign --force --sign - "${MACOS_DIR}/alluvium-bin"
codesign --force --sign - "${APP_DIR}"

# Build DMG image with Applications symlink
if command -v hdiutil >/dev/null 2>&1; then
  DMG_STAGE="$(mktemp -d)"
  cp -R "${APP_DIR}" "${DMG_STAGE}/"
  ln -s /Applications "${DMG_STAGE}/Applications"
  DMG_OUT="${REPO_ROOT}/releases/macos/Alluvium-${VERSION}-macos-${ARCH_LABEL}.dmg"
  rm -f "${DMG_OUT}"
  echo "==> Creating ${DMG_OUT}..."
  hdiutil create -volname "Alluvium" -srcfolder "${DMG_STAGE}" -ov -format UDZO "${DMG_OUT}"
  rm -rf "${DMG_STAGE}"
fi

echo "==> Done! macOS DMG created in ${REPO_ROOT}/releases/macos/"
ls -lh "${REPO_ROOT}/releases/macos/"
