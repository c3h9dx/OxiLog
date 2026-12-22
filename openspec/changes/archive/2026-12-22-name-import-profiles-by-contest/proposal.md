# Proposal

## Why

Import ADIF w trybie Auto nazywa każdy utworzony profil znakiem i lokatorem. Po imporcie logu z wielu zawodów powstaje lista „SP9ABC JO90”, „SP9ABC JO90 2”, „SP9ABC JO90 3”, z której nie widać, który profil należy do których zawodów.

## What Changes

- Profil tworzony w trybie Auto dla QSO z `CONTEST_ID` dostaje nazwę zawodów z ich definicji, np. „CQ WW DX CW”. Gdy definicji nie ma, nazwą jest sam identyfikator, np. „SAC-CW”.
- Gdy ta nazwa jest zajęta, program dopisuje do niej znak i lokator stacji, a dopiero potem numer.
- Profile dla QSO bez `CONTEST_ID` nazywają się jak dotąd.

Poza zakresem: rok w nazwie, zmiana nazw istniejących profili i zmiana reguł dopasowania profilu.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `adif-exchange`: nowe wymaganie o nazwie profilu tworzonego w trybie Auto.

## Impact

- **Rdzeń** (`crates/core`): nazwy zawodów z `Catalog`, nadawanie nazwy w `store.rs`, parametr importu w `logbook.rs` i `service.rs`.
- **Program** (`crates/app`): przekazanie nazw przy starcie importu, podpowiedź Auto w `pl.ftl` i `en.ftl`.
- **Baza, ustawienia i zależności:** bez zmian.
- **Dokumentacja:** `README.md`, „Import i eksport ADIF”.
