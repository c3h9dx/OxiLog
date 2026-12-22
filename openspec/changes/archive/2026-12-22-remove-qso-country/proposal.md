# Proposal

## Why

Kolumna `country` w QSO powtarza to, co wynika z numeru DXCC: nazwę kraju z listy krajów. Program jej do niczego nie liczy. Czytają ją tylko pole „Nazwa kraju” w Edycji QSO i eksport ADIF, a po ręcznej zmianie numeru DXCC nazwa zostaje stara. Wystarczy numer DXCC, a nazwę można pokazać z listy krajów.

## What Changes

- Tabela `qso` i widok `qso_effective` nie mają kolumny `country`. QSO przechowuje numer DXCC, kontynent i strefy.
- Edycja QSO zamiast pola tekstowego „Nazwa kraju” pokazuje przy numerze DXCC nazwę z listy krajów, tylko do odczytu, zgodną z wpisanym numerem.
- Eksport ADIF nie zapisuje pola `COUNTRY`; kraj jest w polu `DXCC`.
- Import ADIF i zapis QSO z WSJT-X pomijają `COUNTRY`: nie trafia ono do QSO ani do pól dodatkowych, więc nie wraca w eksporcie.
- Kraje skreślone (numery DXCC spoza listy krajów) zachowują numer w QSO, w Edycji QSO i w eksporcie. Zamiast nazwy Edycja QSO pokazuje informację, że numeru nie ma na liście. Osobnej listy krajów skreślonych program nie dostaje, bo nazwa nie jest nigdzie indziej potrzebna.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `dxcc-data`: nazwa kraju w Edycji QSO pochodzi z numeru DXCC i listy krajów, a nie z QSO.
- `adif-exchange`: `COUNTRY` jest pomijane w imporcie i nieobecne w eksporcie; „Wymiana bez utraty danych” dostaje ten wyjątek.

## Impact

- **Baza:** `crates/core/migrations/sqlite/0004_dxcc_qsl.sql` (kolumna i widok) oraz widok w `0005`–`0008`, zmienione w miejscu, bez migracji. Istniejące logi deweloperskie trzeba utworzyć od nowa, np. przez eksport i import ADIF.
- **Rdzeń:** `model.rs` (`DxccFields`), `store.rs`, `logbook.rs`, `adif/map.rs`, `dxcc.rs` (nazwa po numerze), `schema_tests.rs`, `migrate.rs`.
- **Program:** `ui.rs`, `state.rs`, `app.rs`, `i18n.rs`, `pl.ftl`, `en.ftl`, test w `clublog.rs`.
- **Dokumentacja:** `docs/schema.md`, `docs/review-schematu-adif.md`, `docs/review-adif-3.1.8.csv`.
- **Bez zmian:** dyplomy, okno DXCC, zawody, Cluster i mapa biorą nazwy z listy krajów. Wysyłka do Club Log, eQSL i LoTW nie zawiera `COUNTRY`.
- **Zmiana `add-lotw-qso-details`** (niewdrożona) opiera się na tej zmianie i ma być wdrożona po niej.
