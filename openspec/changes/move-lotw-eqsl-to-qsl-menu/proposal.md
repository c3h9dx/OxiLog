# Propozycja: LoTW i eQSL w menu QSL

## Why

Polecenia dotyczące potwierdzeń są dziś w dwóch menu: wysyłka i pobieranie LoTW i eQSL w Log → Serwisy, a import z pliku w QSL. Wyłączony serwis nie ma w menu żadnej pozycji, więc operator nie widzi, że program go obsługuje.

## What Changes

- Menu QSL ma trzy grupy oddzielone kreskami, na wszystkich systemach:
  1. Drukuj karty…
  2. LoTW: „Wyślij oczekujące do LoTW”, „Pobierz potwierdzenia z LoTW”, „Importuj potwierdzenia LoTW z ADIF…”
  3. eQSL: „Wyślij oczekujące do eQSL”, „Pobierz potwierdzenia z eQSL”, „Importuj potwierdzenia eQSL z ADIF…”
- Pozycje wysyłki i pobierania są w menu zawsze. Gdy serwis jest wyłączony albo polecenia nie da się teraz wykonać, są nieaktywne.
- Import z pliku ADIF jest aktywny przy każdym otwartym logu, także przy wyłączonym serwisie: plik nie wymaga konta.
- Wspólna pozycja „Importuj potwierdzenia…” i okno z pytaniem o rodzaj potwierdzeń znikają. Rodzaj wynika z wybranej pozycji, więc program od razu pyta o plik.
- „Wyślij oczekujące do Club Log” przechodzi do menu Synchronizacja, pod kreskę. Też jest widoczne zawsze, a nieaktywne, gdy Club Log jest wyłączony. Podmenu Log → Serwisy znika.

Poza zakresem: przebieg wysyłki, pobierania i importu, raporty, wpisy w Dzienniku i karta Serwisy w Ustawieniach.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `workspace-windows`: zawartość menu QSL, jego grupy i dostępność pozycji.
- `club-log`: miejsce polecenia Club Log.
- `online-services`: miejsce poleceń serwisów i widoczność poleceń wyłączonego serwisu.

## Impact

- `crates/app`: `menubar.rs`, `menu_macos.rs`, `services.rs` (lista poleceń), `state.rs` (polecenie importu z rodzajem), `app.rs`, `ui.rs` i `main_dialogs.rs` (bez okna wyboru rodzaju), `locales/*.ftl` oraz testy menu i okien dialogowych.
- Dokumentacja: `README.md`, `docs/eqsl.md`, `docs/lotw.md`, `docs/club-log.md`.
- `oxilog-core`, baza i plik ustawień bez zmian.
- Zależność: `add-qsl-label-printing` wprowadza menu QSL. Tę zmianę wdraża się na jej kodzie i archiwizuje po niej.
