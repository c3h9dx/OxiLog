# Spike 1.5: tqsl.exe na Windows

Pliki:
- `tqsl-cli-test.ps1`: skrypt próby;
- `qso-test.adi`: wymyślone QSO SP9XX, 20M CW, 2024-01-15;
- `qso-przed-certyfikatem.adi`: to samo QSO z 2010-01-01, sprzed okresu certyfikatu;
- `qso-inny-lokator.adi`: inne wymyślone QSO z `MY_GRIDSQUARE` AA00, do sprawdzenia `-f report` (podpis tylko do pliku, bez wysyłki).

Uruchomienie w PowerShell, w katalogu z tymi plikami:

```powershell
powershell -ExecutionPolicy Bypass -File .\tqsl-cli-test.ps1 -Location "KO10cc"
```

`-Location` to nazwa lokalizacji stacji z TQSL; skrypt wypisuje dostępne. `-TqslDir` podaje katalog TQSL, gdy nie jest w `Program Files (x86)\TrustedQSL`.

Skrypt pracuje na kopii `%APPDATA%\TrustedQSL` (zmienna `TQSLDIR`), ze świeżą bazą duplikatów, i nie wysyła nowych QSO. Kopię usuwa na końcu. Wynik zapisuje w `wyniki.txt`, a pliki diagnostyczne w `diag-*.txt`.
