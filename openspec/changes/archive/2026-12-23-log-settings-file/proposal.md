# Proposal

## Why

Dziennik podaje przy starcie katalog danych, ale nie mówi, z jakiego pliku program wziął ustawienia ani czy w ogóle go odczytał. Gdy pliku nie ma albo ma błąd składni, program po cichu startuje z ustawieniami domyślnymi i operator nie wie dlaczego.

## What Changes

- Przy starcie Dziennik dostaje wpis INFO z pełną ścieżką pliku, z którego program odczytał ustawienia.
- Gdy pliku nie ma, wpis INFO podaje ścieżkę, pod którą program go szukał, i użycie ustawień domyślnych.
- Gdy pliku nie da się odczytać, wpis WARN podaje ścieżkę, przyczynę i użycie ustawień domyślnych. Dla błędu składni przyczyną jest miejsce w pliku.

Poza zakresem: wybór innego pliku ustawień, kopia uszkodzonego pliku, wpisy o zapisie ustawień oraz informacja poza Dziennikiem.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `app-log`: wpis o źródle ustawień przy starcie programu.

## Impact

- **Program** (`crates/app/src/store.rs`, `app.rs`): odczyt ustawień zwraca też swój wynik, a start dodaje wpis.
- **README:** opis wpisów w sekcji „Dziennik programu”.
- **Rdzeń, format ustawień, teksty interfejsu i zależności:** bez zmian.
