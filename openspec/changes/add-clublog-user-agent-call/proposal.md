# Proposal

## Why

Club Log wymaga, żeby każde zapytanie do REST API miało w `User-Agent` nazwę programu, wersję i znak operatora, do którego należy token, np. `OxiLog/0.1.0 (SP9ABC)`. OxiLog wysyła samo `OxiLog/<wersja>`, więc łamie tę zasadę przy każdej wysyłce QSO i ryzykuje blokadę dostępu.

## What Changes

- Sekcja Club Log w Ustawieniach ma pole „Znak właściciela tokenu”.
- Każde zapytanie do Club Log (wysyłka QSO i pobieranie zamówień OQRS) ma ten znak w `User-Agent`.
- Bez poprawnego znaku polecenia Club Log są niedostępne, a sekcja mówi, czego brakuje. Po aktualizacji programu znak trzeba wpisać raz.
- Pozostałe połączenia (eQSL, LoTW, QRZ.com, HamQTH, zbiory danych) zachowują `User-Agent` bez danych użytkownika.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities
- `club-log`: znak właściciela tokenu w koncie Club Log i w każdym zapytaniu.
- `product-identity`: postać `User-Agent` dla Club Log.

## Impact

- `crates/app`: ustawienia Club Log (`settings.rs`, `state.rs`, `app.rs`, `ui.rs`), `clublog.rs`, `services.rs`, `locales/*.ftl`.
- Dokumentacja: `docs/club-log.md`.
- Warunek dla prób na prawdziwym koncie w `add-clublog-oqrs`.
- Bez zmian w `oxilog-core`, w bazie i w zależnościach.
