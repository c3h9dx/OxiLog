# Tasks

## 1. Migawka i reguły

- [x] 1.1 Dodać `LogSnapshot` i `SqliteStore::snapshot()` (design D1). Weryfikacja: test, w którym migawka logu z nadpisaniami, potwierdzeniami, stanami wysłania, polami dodatkowymi i QSO bez profilu, zapisana do pustego logu, daje po odczycie taką samą migawkę.
- [x] 1.2 Dodać w `sync.rs` porównanie profili i QSO z listą różnic (design D3, D4). Weryfikacja: testy scenariuszy wymagań „Porównanie Profili QSO” i „Dane pomijane w porównaniu QSO” oraz różnicy każdego porównywanego pola QSO.
- [x] 1.3 Dodać `plan()`: spójność danych, mapowanie profili, podział QSO i pytania (design D2). Weryfikacja: testy na danych w pamięci scenariuszy wymagań o odpowiedniku profilu, profilach bez nowych QSO, QSO obecnych na masterze i podwójnie zalogowanych, w tym granicy 5 minut (300 s to duplikat, 301 s nie), oraz niespójnych danych.

## 2. Zapis

- [x] 2.1 Dodać `Logbook::sync_import` z zapisem w jednej transakcji i raportem (design D5, D6). Weryfikacja: testy na bazie scenariuszy wymagań o kopii, zapisie nowych QSO, imporcie w całości albo wcale i raporcie, w tym trzech kolejnych importów z jedną kopią i zmiany profilu między pytaniem a zapisem.
- [x] 2.2 Dodać `Logbook::receive_profiles` i `Error::SyncProfilesDiffer` (design D7). Weryfikacja: testy na bazie scenariuszy wymagań o wysyłce (w tym blokady nowego i już obecnego profilu), niezgodnym profilu i ostrzeżeniu o takim samym profilu.
- [x] 2.3 Dodać test całej drogi na dwóch logach: profil z mastera na slave, QSO na slave, import, zdjęcie blokady i poprawka profilu na slave, nowe QSO, drugi import z kopią. Weryfikacja: liczby raportu i zawartość mastera po każdym kroku.

## 3. Usługa i Dziennik

- [x] 3.1 Dodać polecenia `SyncSnapshot`, `SyncImport` i `ReceiveProfiles` z odpowiedziami (design D8). Weryfikacja: test usługi z pytaniem, zgodą i `Error::LogChanged` po zmianie logu.
- [x] 3.2 Dodać `journal()` dla wyników, pytań i błędów. Weryfikacja: testy treści i poziomu wpisów ze wszystkich scenariuszy wymagania „Wpisy synchronizacji w Dzienniku” oraz wpisu DEBUG przy pytaniu i ERROR przy niespójnych danych.

## 4. Sprawdzenie całości

- [x] 4.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-log-sync-import --strict`. Weryfikacja: wszystkie trzy przechodzą.

## Workflow follow-up

- Następna zmiana `add-log-sync-network`: wykrywanie w sieci, połączenie, menu „Synchronizacja”, okna i zapis wpisów `journal()` do Dziennika.
- Osobna zmiana: okno grupy QSO dla raportu i kategorii dyplomów.
