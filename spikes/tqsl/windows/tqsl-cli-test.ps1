# Spike add-lotw-sync 1.5: tqsl.exe z wiersza poleceń na Windows (design D6).
#
# Uruchomienie (PowerShell, w katalogu z tym plikiem i plikami .adi):
#   powershell -ExecutionPolicy Bypass -File .\tqsl-cli-test.ps1 -Location "KO10cc"
#
# Bezpieczeństwo:
# - Działa na KOPII katalogu danych TQSL (%APPDATA%\TrustedQSL), wskazanej zmienną TQSLDIR.
#   Prawdziwa baza wysłanych QSO, certyfikaty i lokalizacje zostają nietknięte.
# - Nie wysyła nowych QSO do LoTW. Wymyślone QSO jest najpierw podpisywane do pliku (bez -u),
#   a próby z -u dotyczą tylko tego samego, już podpisanego QSO (TQSL pomija duplikat przed
#   wysyłką) albo nieistniejącej lokalizacji (błąd przed podpisem).
# - Na końcu kopia (z kluczem prywatnym) jest usuwana. Wynik trafia do wyniki.txt obok skryptu.
param(
    [string]$Location = "KO10cc",
    [string]$TqslDir = ""
)
$ErrorActionPreference = "Stop"
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$out = Join-Path $here "wyniki.txt"
"Spike tqsl.exe $(Get-Date -Format s)" | Set-Content -Encoding UTF8 $out
[Console]::OutputEncoding = [Text.Encoding]::UTF8
function Log($text) { Write-Host $text; Add-Content -Encoding UTF8 -Path $out -Value $text }

# 1. tqsl.exe
if (-not $TqslDir) {
    foreach ($d in @("${env:ProgramFiles(x86)}\TrustedQSL", "$env:ProgramFiles\TrustedQSL")) {
        if (Test-Path (Join-Path $d "tqsl.exe")) { $TqslDir = $d; break }
    }
}
$tqsl = Join-Path $TqslDir "tqsl.exe"
if (-not (Test-Path $tqsl)) { throw "Nie znaleziono tqsl.exe; podaj -TqslDir" }
Log "tqsl.exe: $tqsl"
$pe = [IO.File]::ReadAllBytes($tqsl); $off = [BitConverter]::ToInt32($pe, 0x3C)
Log ("tqsl.exe maszyna PE: {0:X}" -f [BitConverter]::ToUInt16($pe, $off + 4))

# 2. Kopia katalogu danych TQSL
$src = Join-Path $env:APPDATA "TrustedQSL"
if (-not (Test-Path $src)) { throw "Brak $src" }
foreach ($f in @("station_data", "certs\user")) { if (-not (Test-Path (Join-Path $src $f))) { throw "Brak $src\${f} - TQSL na tym komputerze nie ma lokalizacji stacji albo certyfikatu" } }
$work = Join-Path $env:TEMP ("oxilog-tqsl-test-" + [Guid]::NewGuid().ToString("N").Substring(0, 8))
Copy-Item $src $work -Recurse
# Świeża baza duplikatów w kopii: bez wpisów z prawdziwego TQSL.
Get-ChildItem $work -File | Where-Object { $_.Name -match '^(uploaded\.db|data\.mdb|lock\.mdb|__db\..*|log\..*)$' } | Remove-Item -Force
$env:TQSLDIR = $work
$copyStart = Get-Date
Log "TQSLDIR (kopia): $work"
$station = Join-Path $work "station_data"
if (Test-Path $station) {
    $names = ([xml](Get-Content $station -Raw)).StationDataFile.StationData | ForEach-Object { $_.name }
    Log ("Lokalizacje: " + ($names -join ", "))
    if ($names -notcontains $Location) { Log "UWAGA: brak lokalizacji '$Location'; podaj -Location z listy powyżej" }
}

function Run($name, [string[]]$tqslArgs) {
    $diag = Join-Path $here "diag-$name.txt"
    if (Test-Path $diag) { Remove-Item $diag }
    $stdout = Join-Path $here "stdout-$name.txt"
    $stderr = Join-Path $here "stderr-$name.txt"
    $all = $tqslArgs + @("-t", $diag)
    Log ""
    Log "=== $name"
    Log ("tqsl " + ($all -join " "))
    $t = [Diagnostics.Stopwatch]::StartNew()
    $p = Start-Process -FilePath $tqsl -ArgumentList $all -Wait -PassThru -WorkingDirectory $here `
        -RedirectStandardOutput $stdout -RedirectStandardError $stderr
    Log ("kod wyjścia: {0}, czas: {1:N1} s" -f $p.ExitCode, $t.Elapsed.TotalSeconds)
    foreach ($f in @($stdout, $stderr)) {
        $c = Get-Content $f -Raw -ErrorAction SilentlyContinue
        if ($c) { Log ("--- " + (Split-Path -Leaf $f)); Log $c.Trim() }
    }
    if (Test-Path $diag) {
        Log "--- diag (ostatnie 40 wierszy)"
        Get-Content $diag -Tail 40 | ForEach-Object { Log $_ }
    } else { Log "--- diag: brak pliku" }
}

$qso = Join-Path $here "qso-test.adi"
$old = Join-Path $here "qso-przed-certyfikatem.adi"
$grid = Join-Path $here "qso-inny-lokator.adi"
$tq8 = Join-Path $here "test.tq8"
try {
    Run "wersja" @("-v")
    # Podpis wymyślonego QSO do pliku, bez wysyłki: kod 0 i rekord w bazie duplikatów kopii.
    Run "podpis-do-pliku" @("-x", "-d", "-a", "compliant", "-l", $Location, "-o", $tq8, $qso)
    # Zabezpieczenie: podpis musiał zapisać bazę duplikatów w KOPII. Jeśli nie, TQSL użył
    # prawdziwego katalogu albo nic nie podpisał, więc kroki z -u mogłyby wysłać QSO do LoTW.
    $changed = Get-ChildItem $work -Recurse -File | Where-Object { $_.LastWriteTime -gt $copyStart }
    if (-not $changed -or -not (Test-Path $tq8)) {
        Log "PRZERWANE: podpis nie zmienił kopii katalogu TQSL albo nie utworzył test.tq8; kroki z -u pominięte."
        return
    }
    Log ("Zmienione w kopii: " + (($changed | ForEach-Object { $_.Name }) -join ", "))
    # To samo QSO z -u: duplikat, TQSL nie powinien niczego wysłać (oczekiwany kod 8 albo 14).
    Run "duplikat-z-wysylka" @("-x", "-d", "-u", "-a", "compliant", "-l", $Location, $qso)
    # Nieistniejąca lokalizacja z -u: błąd przed podpisem.
    Run "zla-lokalizacja" @("-x", "-d", "-u", "-a", "compliant", "-l", "OxiLog-nie-ma-takiej", $qso)
    # QSO sprzed certyfikatu, bez wysyłki: co robi -a compliant (oczekiwany kod 8 albo 9).
    Run "przed-certyfikatem" @("-x", "-d", "-a", "compliant", "-l", $Location, "-o", (Join-Path $here "old.tq8"), $old)
    # Tryb „zgłaszaj” (design D2, D6), bez wysyłki: MY_GRIDSQUARE AA00 inny niż w lokalizacji,
    # oczekiwany błąd niezgodności lokalizacji zamiast podpisu.
    Run "inny-lokator-report" @("-x", "-d", "-a", "compliant", "-f", "report", "-l", $Location, "-o", (Join-Path $here "grid.tq8"), $grid)
    # Opcja -f report z wysyłką na duplikacie: TQSL musi ją przyjąć (oczekiwany kod 8 albo 14).
    Run "duplikat-report" @("-x", "-d", "-u", "-a", "compliant", "-f", "report", "-l", $Location, $qso)
}
finally {
    Remove-Item $work -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item $tq8, (Join-Path $here "old.tq8"), (Join-Path $here "grid.tq8") -ErrorAction SilentlyContinue
    Log ""
    Log "Kopia danych TQSL usunięta: $(-not (Test-Path $work))"
    Log "Zapisz, czy przy którejś próbie pojawiło się okno TQSL albo konsola."
}
