# Proposal

## Why

W wielu zawodach stacje podają lokator. Definicja zawodów potrafi zapisać odebraną strefę CQ, strefę ITU i stan we właściwych polach QSO, ale lokator zostaje tylko w tekście wymiany. VUCC, które liczy z lokatora korespondenta, nie widzi więc łączności z takich zawodów.

## What Changes

- **`adif: Some(Grid)`** w polu wymiany: odebrany lokator trafia także do lokatora korespondenta w QSO, więc od razu liczy się w VUCC.
- **`check: Some(Grid)`** w polu wymiany: przyjmuje tylko lokator Maidenhead z 4, 6 albo 8 znakami i wskazuje błąd przed zapisem, np. przy `JO9O` z literą O zamiast zera.
- **Edycja QSO:** późniejsza zmiana tekstu wymiany nie zmienia lokatora, tak jak dziś nie zmienia stref i stanu.

Poza zakresem:

- mnożnik z czterech znaków lokatora, punkty za odległość oraz azymut i odległość z odebranego lokatora w New QSO;
- lokator w QSO zapisanych wcześniej albo zaimportowanych z pliku;
- nowe definicje zawodów w paczce i zamiana skrótów regionów na kody ADIF.

## Capabilities

### New Capabilities

### Modified Capabilities

- `contests`: lokator jako pole ADIF wskazywane w wymianie i jako reguła poprawności pola.
- `qso-logging`: odebrany lokator w polu lokatora QSO i niezależność lokatora od poprawek tekstu wymiany.

## Impact

- **`crates/core/src/contest.rs`:** nowe wartości `Grid` w `Adif` i `Check` oraz lokator w odczytanej wymianie.
- **`crates/app/src/app.rs`:** zapis QSO w trybie Contest.
- **Dokumentacja:** `docs/contest-definitions.md`.
- **Istniejące definicje:** działają bez zmian. Definicji z `Grid` starsza wersja programu nie wczyta.
- **Baza, eksport ADIF i Cabrillo, Dziennik i zależności:** bez zmian. Kolumna `grid` już istnieje, a odmowa zapisu z powodu błędnej wymiany ma już wpis ERROR.
