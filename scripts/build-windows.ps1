# Build Alluvium (Rust + GTK4/Libadwaita) portable bundle for Windows
$ErrorActionPreference = "Stop"

$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
$CargoToml = Join-Path $RepoRoot "src-gtk\Cargo.toml"
$VersionLine = Select-String -Path $CargoToml -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1
$Version = $VersionLine.Matches[0].Groups[1].Value

Write-Host "==> Building Alluvium v$Version for Windows (GTK4 / Libadwaita)..."
cargo build --release --manifest-path $CargoToml

$BinPath = Join-Path $RepoRoot "src-gtk\target\release\alluvium-gtk.exe"
$PortableDir = Join-Path $RepoRoot "releases\portable\Alluvium-Portable-Windows-x64"
$ZipOut = Join-Path $RepoRoot "releases\portable\Alluvium_${Version}_windows_x64_portable.zip"

if (Test-Path $PortableDir) { Remove-Item -Recurse -Force $PortableDir }
New-Item -ItemType Directory -Force -Path $PortableDir | Out-Null

Copy-Item $BinPath (Join-Path $PortableDir "Alluvium.exe")
Set-Content -Path (Join-Path $PortableDir "portable.txt") -Value "Alluvium Portable Mode Enabled. Settings, history, and binaries are stored in .\portable_data\"

Compress-Archive -Path "$PortableDir\*" -DestinationPath $ZipOut -Force

Write-Host "==> Done! Portable ZIP created at $ZipOut"
