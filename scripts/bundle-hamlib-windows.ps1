# Hamlib dla Windows: instalator setup.exe i archiwum .zip (add-hamlib-platforms D1).
#
# Pobiera oficjalne wydanie hamlib-w64 z GitHuba, sprawdza sumę SHA-256 i kopiuje do
# target\hamlib-bundle:
#   libhamlib-4.dll i DLL, które ona importuje (całe drzewo zależności z katalogu bin),
#   LICENSES\  licencje Hamlib i libusb (D7).
#
# Importy DLL czyta sam skrypt z tabeli importów PE, bez dumpbin i objdump. Gdy zestaw DLL
# różni się od listy $Expected albo DLL importuje bibliotekę spoza wydania i spoza listy
# bibliotek Windows, skrypt kończy się błędem (jak bundle-hamlib.sh na macOS). Przy nowej
# wersji Hamlib popraw $Version, $Sha256 i ewentualnie $Expected.
#
# Uruchomienie: powershell -ExecutionPolicy Bypass -File scripts\bundle-hamlib-windows.ps1
#               [-OutDir <katalog>] [-Zip <pobrany hamlib-w64-4.7.2.zip>]
param(
    [string]$OutDir = "",
    [string]$Zip = ""
)
$ErrorActionPreference = "Stop"
# Windows PowerShell 5.1 uruchomiony z PowerShella 7 dziedziczy jego PSModulePath i nie znajduje
# wtedy Get-FileHash ani Expand-Archive. Zmiana dotyczy tylko tego procesu.
if ($PSVersionTable.PSVersion.Major -lt 6) { $env:PSModulePath = "$PSHOME\Modules" }

$Version = "4.7.2"
$Sha256 = "8553bc6c5c6032e8debf99c017e98f58fed7e07e7c25d04815dc3e8bbe3304c7"
$Url = "https://github.com/Hamlib/Hamlib/releases/download/$Version/hamlib-w64-$Version.zip"
# DLL obok oxilog.exe. libgcc_s_seh-1.dll z wydania nie jest importowana, więc jej nie ma.
$Expected = @("libhamlib-4.dll", "libusb-1.0.dll", "libwinpthread-1.dll")
# Biblioteki systemu Windows, których nie dołączamy.
$System = @("kernel32.dll", "msvcrt.dll", "advapi32.dll", "iphlpapi.dll", "ws2_32.dll", "user32.dll",
    "shell32.dll", "ole32.dll", "setupapi.dll", "cfgmgr32.dll", "winusb.dll", "bcrypt.dll", "ntdll.dll")

function Fail($text) { throw "bundle-hamlib-windows: $text" }

# Nazwy DLL z tabeli importów pliku PE (PE32 i PE32+).
function Get-PeImports([string]$Path) {
    $b = [IO.File]::ReadAllBytes($Path)
    $pe = [BitConverter]::ToInt32($b, 0x3C)
    if ([BitConverter]::ToUInt32($b, $pe) -ne 0x4550) { Fail "$Path nie jest plikiem PE" }
    $coff = $pe + 4
    $sections = [BitConverter]::ToUInt16($b, $coff + 2)
    $optSize = [BitConverter]::ToUInt16($b, $coff + 16)
    $opt = $coff + 20
    $dirs = if ([BitConverter]::ToUInt16($b, $opt) -eq 0x20b) { $opt + 112 } else { $opt + 96 }
    $importRva = [BitConverter]::ToUInt32($b, $dirs + 8)
    $table = $opt + $optSize
    $toOffset = {
        param([uint32]$rva)
        for ($i = 0; $i -lt $sections; $i++) {
            $s = $table + 40 * $i
            $va = [BitConverter]::ToUInt32($b, $s + 12)
            $size = [Math]::Max([BitConverter]::ToUInt32($b, $s + 8), [BitConverter]::ToUInt32($b, $s + 16))
            if ($rva -ge $va -and $rva -lt $va + $size) { return $rva - $va + [BitConverter]::ToUInt32($b, $s + 20) }
        }
        Fail "$Path`: adres $rva poza sekcjami"
    }
    $names = @()
    if ($importRva -eq 0) { return $names }
    $d = & $toOffset $importRva
    while ($true) {
        $nameRva = [BitConverter]::ToUInt32($b, $d + 12)
        if ($nameRva -eq 0) { break }
        $n = & $toOffset $nameRva
        $end = $n
        while ($b[$end] -ne 0) { $end++ }
        $names += [Text.Encoding]::ASCII.GetString($b, $n, $end - $n)
        $d += 20
    }
    return $names
}

$root = Split-Path -Parent $PSScriptRoot
if (-not $OutDir) { $OutDir = Join-Path (Join-Path $root "target") "hamlib-bundle" }
$work = Join-Path ([IO.Path]::GetTempPath()) ("oxilog-hamlib-" + [Guid]::NewGuid().ToString("N").Substring(0, 8))
New-Item -ItemType Directory -Path $work | Out-Null
try {
    if (-not $Zip) {
        $Zip = Join-Path $work "hamlib.zip"
        Write-Host "Pobieranie $Url"
        $ProgressPreference = "SilentlyContinue"
        Invoke-WebRequest -Uri $Url -OutFile $Zip -UseBasicParsing
    }
    $hash = (Get-FileHash -Algorithm SHA256 -Path $Zip).Hash.ToLowerInvariant()
    if ($hash -ne $Sha256) { Fail "suma SHA-256 $hash różni się od oczekiwanej $Sha256" }
    Expand-Archive -Path $Zip -DestinationPath $work
    $release = Join-Path $work "hamlib-w64-$Version"
    $bin = Join-Path $release "bin"

    # Drzewo zależności libhamlib-4.dll w katalogu bin wydania.
    $found = [ordered]@{}
    $queue = [Collections.Generic.Queue[string]]::new()
    $queue.Enqueue("libhamlib-4.dll")
    while ($queue.Count -gt 0) {
        $name = $queue.Dequeue()
        $key = $name.ToLowerInvariant()
        if ($found.Contains($key) -or $System -contains $key -or $key.StartsWith("api-ms-win-")) { continue }
        $file = Get-ChildItem -Path $bin -File | Where-Object { $_.Name -ieq $name } | Select-Object -First 1
        if (-not $file) { Fail "$name nie ma w wydaniu i nie jest biblioteką Windows z listy" }
        $found[$key] = $file.Name
        foreach ($dep in Get-PeImports $file.FullName) { $queue.Enqueue($dep) }
    }
    $got = @($found.Values | Sort-Object)
    $want = @($Expected | Sort-Object)
    if (($got -join ",") -ne ($want -join ",")) { Fail "zestaw DLL ($($got -join ', ')) różni się od oczekiwanego ($($want -join ', '))" }

    if (Test-Path $OutDir) { Remove-Item -Recurse -Force $OutDir }
    $licenses = Join-Path $OutDir "LICENSES"
    New-Item -ItemType Directory -Path $licenses -Force | Out-Null
    foreach ($name in $got) { Copy-Item (Join-Path $bin $name) $OutDir }
    Copy-Item (Join-Path $release "COPYING.LIB.txt") (Join-Path $licenses "hamlib-COPYING.LIB.txt")
    Copy-Item (Join-Path $release "LICENSE.txt") (Join-Path $licenses "hamlib-LICENSE.txt")
    # Nota libusb: ta sama licencja co Hamlib (LGPL 2.1), pełny tekst w pliku obok.
    Set-Content -Path (Join-Path $licenses "libusb-LICENSE.txt") -Encoding ascii -Value @(
        "libusb-1.0.dll is the libusb library: https://github.com/libusb/libusb",
        "",
        "libusb is free software, licensed under the GNU Lesser General Public License,",
        "version 2.1 or (at your option) any later version. The full license text is in",
        "hamlib-COPYING.LIB.txt in this directory."
    )
    Write-Host "Gotowe: $OutDir (Hamlib $Version)"
    Get-ChildItem -Recurse -File $OutDir | ForEach-Object { Write-Host ("  {0} {1}" -f $_.Length, $_.FullName.Substring($OutDir.Length)) }
}
finally {
    Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
}
