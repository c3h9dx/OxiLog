# Próba aktualizacji 0.1.0 → 0.1.1 na Windows z instalatorem NSIS (add-self-update D8, D10):
#   pwsh spikes/self-update/run.ps1 <pusty katalog roboczy>
# Wymaga cargo-packager 0.11.8, python i target\hamlib-bundle (scripts\bundle-hamlib-windows.ps1).
param([Parameter(Mandatory)][string]$Work)
$ErrorActionPreference = "Stop"
$PSNativeCommandUseErrorActionPreference = $true
$here = $PSScriptRoot
$root = (Resolve-Path "$here/../..").Path.Replace('\', '/')
New-Item -ItemType Directory -Force "$Work/www" | Out-Null
$Work = (Resolve-Path $Work).Path.Replace('\', '/')
if (-not $env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR = "$Work/target" }
$env:CARGO_PACKAGER_SIGN_PRIVATE_KEY_PASSWORD = "test"
$state = "$env:USERPROFILE/.oxilog-self-update-spike"
$installed = "$env:LOCALAPPDATA/Spike"
if (Test-Path $installed) { throw "$installed już istnieje: odinstaluj poprzednią próbę" }

cargo packager signer generate --ci --path "$Work/key" | Out-Null
$env:SPIKE_KEY = (Get-Content -Raw "$Work/key.pub").Trim()
$env:SPIKE_URL = "http://127.0.0.1:8765/latest.json"

function Build([string]$Version) {
    $env:SPIKE_VERSION = $Version
    cargo build --release --manifest-path "$here/Cargo.toml"
    $bin = $env:CARGO_TARGET_DIR.Replace('\', '/') + "/release"
    @"
name = "self-update-spike"
product-name = "Spike"
version = "$Version"
identifier = "pl.oxilog.self-update-spike"
category = "Utility"
out-dir = "$Work/$Version"
binaries-dir = "$bin"
binaries = [{ path = "self-update-spike", main = true }]
formats = ["nsis"]
icons = ["$root/assets/icon.ico"]
resources = [
    "$root/target/hamlib-bundle/*.dll",
    { src = "$root/target/hamlib-bundle/LICENSES/*", target = "LICENSES" },
]

[nsis]
installMode = "currentUser"
languages = ["Polish", "English"]
customLanguageFiles = { Polish = "$root/crates/app/windows/Polish.nsh" }
"@ | Set-Content -Encoding utf8NoBOM "$Work/packager-$Version.toml"
    cargo packager --release --config "$Work/packager-$Version.toml"
    Get-Item "$Work/$Version/*setup*.exe"
}
$new = (Build "0.1.1")[-1]
$name = "Spike-0.1.1-windows-x64-setup.exe"
Copy-Item $new "$Work/www/$name"
cargo packager signer sign -k "$Work/key" "$Work/www/$name"
$old = (Build "0.1.0")[-1]
@{ version = "0.1.1"; notes = "Próba"; platforms = @{ "windows-x86_64" = @{
    url = "http://127.0.0.1:8765/$name"; format = "nsis"
    signature = (Get-Content -Raw "$Work/www/$name.sig").Trim() } }
} | ConvertTo-Json -Depth 5 | Set-Content -Encoding utf8NoBOM "$Work/www/latest.json"

# `asInvoker` w manifeście: instalator nie prosi o prawa administratora.
$text = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($old))
"asInvoker w manifeście: " + $text.Contains("asInvoker")

Start-Process $old -ArgumentList "/S" -Wait
"--- po instalacji 0.1.0"
Get-ChildItem -Recurse $installed | ForEach-Object { $_.FullName }
foreach ($file in "self-update-spike.exe", "uninstall.exe", "libhamlib-4.dll", "libusb-1.0.dll", "libwinpthread-1.dll", "LICENSES/libusb-LICENSE.txt") {
    if (-not (Test-Path "$installed/$file")) { throw "brak $file" }
}
"wpis HKCU: " + (Get-ItemProperty "HKCU:/Software/Microsoft/Windows/CurrentVersion/Uninstall/Spike").DisplayVersion
"wpis HKLM: " + (Test-Path "HKLM:/Software/Microsoft/Windows/CurrentVersion/Uninstall/Spike")

if (Test-Path $state) { Remove-Item -Recurse $state }
New-Item -ItemType Directory $state | Out-Null
"auto" | Set-Content "$state/config.txt"
$server = Start-Process python -ArgumentList "-m", "http.server", "8765", "--bind", "127.0.0.1", "--directory", "$Work/www" -PassThru
try {
    Start-Process "$installed/self-update-spike.exe"
    $ok = $false
    foreach ($i in 1..90) {
        Start-Sleep 1
        if ((Test-Path "$state/log.txt") -and (Select-String -Quiet '^\[0\.1\.1 .*\] end$' "$state/log.txt")) { $ok = $true; break }
    }
    "--- przebieg"
    if (Test-Path "$state/log.txt") { Get-Content "$state/log.txt" }
    "wersja po aktualizacji: " + (Get-ItemProperty "HKCU:/Software/Microsoft/Windows/CurrentVersion/Uninstall/Spike").DisplayVersion
    if (-not $ok) {
        Get-Process | Where-Object { $_.MainWindowTitle } | Select-Object ProcessName, MainWindowTitle
        throw "nowa wersja się nie uruchomiła"
    }
} finally { Stop-Process $server }
Start-Process "$installed/uninstall.exe" -ArgumentList "/S" -Wait
Start-Sleep 3
"po odinstalowaniu zostało: " + (Test-Path $installed)
