# Propozycja: druk naklejek QSL i menu QSL

## Why

Po zmianie `add-qsl-card-sending` program wie, które karty czekają na druk, ale nie umie ich wydrukować. Operator, który nakleja dane łączności na gotowe karty, musi eksportować log i układać naklejki w innym programie.

## What Changes

- Nowe menu **QSL** między Dyplomami a Oknem, z poleceniami:
  - **Drukuj karty…** otwiera nowe okno,
  - **Importuj potwierdzenia…** przechodzi tu z menu Log, bez zmiany działania.
- Okno „Drukuj karty QSL” pokazuje karty „w kolejce do druku”, podzielone na naklejki, z wyborem kart, drogi, arkusza, pierwszej wolnej naklejki i przesunięcia wydruku.
- Program tworzy arkusz naklejek w rzeczywistych wymiarach. Ma gotowy format Avery L7160 i własny format z wymiarami podanymi przez użytkownika.
- Na macOS druk idzie przez systemowe okno drukowania z podglądem, zawsze w skali 100%. Na Windows i Linuksie program otwiera PDF w domyślnym podglądzie i przypomina o skali 100%.
- Po wydruku program pyta, czy oznaczyć wydrukowane karty jako wysłane.
- Strona próbna z samymi obrysami naklejek.

Poza zakresem: zbiorcze dodawanie kart do kolejki (na razie tylko w Edycji QSO), druk na samej karcie, adresy i koperty, własna treść i czcionka naklejki, systemowe okno drukowania na Windows i Linuksie, historia wydruków.

## Capabilities

### New Capabilities

- `qsl-labels`: wybór kart do druku, podział na naklejki, arkusz, druk i oznaczanie kart jako wysłanych.

### Modified Capabilities

- `workspace-windows`: menu QSL w kolejności menu i jego zawartość.

## Impact

- **Zależności:** wymaga `add-qsl-card-sending` (stan, droga i manager karty).
- **Rdzeń** (`crates/core`): odczyt kart w kolejce i oznaczenie wielu QSO jako wysłane.
- **Program** (`crates/app`): generator arkusza, okno, menu w `menubar.rs` i `menu_macos.rs`, ustawienia lokalne, tłumaczenia pl i en.
- **Nowe pakiety:** `krilla` (PDF, MIT/Apache 2.0), `ttf-parser` (już w drzewie zależności) i na macOS `objc2-pdf-kit`.
- **Czcionka DejaVu** w programie, ok. 1,7 MB, z plikiem licencji. Zmiana `add-third-party-licenses` ma objąć także ją i nowe pakiety.
- **Baza:** bez zmian schematu.
- **Dokumentacja:** `README.md`, `docs/eqsl.md`.
- Rozwiązanie jest sprawdzone próbą w `spikes/qsl-labels`; wymiary arkusza są potwierdzone wydrukiem.
