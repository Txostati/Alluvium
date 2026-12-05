# Alluvium — Windows Release & Portable Builder (PowerShell)
$ErrorActionPreference = "Stop"
$Version = "0.1.0"

Write-Host "==> Building Alluvium v$Version for Windows (NSIS .exe, .msi, and Portable .zip)..."
npm run build
npx tauri build

$ReleaseDir = "releases\windows"
$PortableDir = "releases\portable\Alluvium-Portable-Windows-x64"
New-Item -ItemType Directory -Force -Path $ReleaseDir | Out-Null
New-Item -ItemType Directory -Force -Path $PortableDir | Out-Null

# Copy NSIS Setup .exe and .msi installers
Get-ChildItem "src-tauri\target\release\bundle\nsis\*.exe" -ErrorAction SilentlyContinue | Copy-Item -Destination $ReleaseDir
Get-ChildItem "src-tauri\target\release\bundle\msi\*.msi" -ErrorAction SilentlyContinue | Copy-Item -Destination $ReleaseDir

# Create Portable Windows Bundle
Copy-Item "src-tauri\target\release\alluvium.exe" "$PortableDir\Alluvium.exe"
Set-Content -Path "$PortableDir\portable.txt" -Value "Alluvium Portable Mode Enabled. Settings, history, and binaries are stored in .\portable_data\"
Compress-Archive -Path "$PortableDir\*" -DestinationPath "releases\portable\Alluvium_${Version}_windows_x64_portable.zip" -Force

Write-Host "==> Done! Windows installers and Portable ZIP are in .\releases\"
