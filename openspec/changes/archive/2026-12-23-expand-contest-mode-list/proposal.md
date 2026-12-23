# Proposal

## Why

W trybie Contest lista emisji w New QSO pokazuje tylko nazwy z definicji zawodów. Gdy definicja podaje emisję ogólną, np. SSB, operator nie może wybrać wstęgi, choć program przyjmuje QSO w USB i LSB jako SSB. Na liście nie ma też PSK31, gdy zawody podają PSK.

## What Changes

- Lista emisji w New QSO w układzie Contest zawiera emisję z definicji i zaraz po niej wszystkie znane programowi emisje, które się do niej zaliczają: SSB daje SSB, USB i LSB, a PSK daje PSK, PSK31, PSK63 i PSK125.
- Lista zawiera dokładnie to, co program przyjmie przy zapisie QSO: obowiązuje ta sama zasada emisji ogólnej ADIF.
- Wybór USB albo LSB przestawia radio na tę wstęgę. SSB zostaje na liście i nadal samo dobiera wstęgę do częstotliwości.
- Definicje zawodów, kontrola przy zapisie, wynik i Cabrillo zostają bez zmian.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `qso-entry`: zawartość listy emisji w układzie Contest.

## Impact

- `crates/core/src/band.rs`: emisje z katalogu, które spełniają emisję z definicji.
- `crates/app/src/contest_app.rs` (`contest_modes`), testy w `app.rs`.
- `README.md`, opis New QSO w trybie Contest.
- Ustawienia, baza, zależności i Dziennik bez zmian: wybór emisji nie ma dziś wpisu i nie dostaje nowego.
