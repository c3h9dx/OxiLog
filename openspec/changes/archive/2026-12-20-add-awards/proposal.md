# Propozycja: Dyplomy

## Why

HLog pokazuje stan DXCC tylko dla bieżącego znaku (okno DXCC) i nie ma żadnego zestawienia postępu w programach dyplomowych. Krótkofalowiec, który poluje na brakujące kraje albo szczyty, musi to liczyć poza programem. Wszystkie potrzebne dane (kraj DXCC, pasmo, emisja, referencje, potwierdzenia) są już w logu.

## What Changes

- Nowe okno **Dyplomy** w nowym menu Dyplomy (między Operator a Okno), zawsze osobne okno systemowe (jak Dziennik programu), także w trybie jednookienkowym. Po lewej lista dyplomów z licznikami, po prawej szczegóły wybranego dyplomu.
- Szczegóły są dopasowane do rodzaju dyplomu. W tej zmianie dwa dyplomy, reprezentujące dwa typy list:
  - **DXCC** (lista zamknięta): pełna lista aktualnych krajów z cty.csv w tabeli z macierzą pasm (P / Z / .), przełącznikiem grupy emisji (Mix / CW / Fonia / Cyfr.), opcją ukrycia nierobionych krajów i polem szukania; pod tabelą stałe podsumowanie liczby krajów per pasmo w wierszach CW / Data / Phone / Mix × wkd / cfd z kolumną Razem.
  - **SOTA** (lista otwarta): tylko zrobione szczyty: Referencja, liczba QSO, data pierwszego QSO i kolumny pasm z literami grup emisji (C / D / F); w nagłówku liczba szczytów, asocjacji i regionów oraz pole szukania; pod tabelą stałe podsumowanie liczby szczytów per pasmo w wierszach CW / Data / Phone / Mix (wkd) z kolumną Razem.
- Kolumny pasm: stały zestaw dla dyplomu (DXCC 160M–6M, SOTA 160M–70CM) plus pasma spoza zestawu, na których są łączności.
- Potwierdzenie liczy się tylko z LoTW albo karty QSL. eQSL nie liczy się w dyplomach niezależnie od ustawienia okna DXCC.
- Usunięte kraje DXCC (spoza cty.csv) są pomijane.
- Zestawienie „zrobione/potwierdzone” z rdzenia dostaje liczbę QSO i czas pierwszego QSO w każdej grupie (potrzebne dla SOTA).

Poza zakresem (kolejne zmiany): WAZ, WAC, WAS, IOTA, POTA, WWFF, usunięte kraje DXCC, grupowanie SOTA po asocjacji, nazwy i punkty szczytów.

## Capabilities

### New Capabilities
- `awards`: okno Dyplomy i zasady liczenia postępu w dyplomach (DXCC, SOTA), w tym tabele szczegółów i podsumowania per pasmo.

### Modified Capabilities
- `workspace-windows`: okno Dyplomy, jak Dziennik, zachowuje stan otwarcia przy zmianie trybu pracy i nie należy do układów Standard/Contest.

## Impact

- `crates/core`: `WorkedRow` i zapytanie `worked_summary()` w `store.rs` (liczba QSO, pierwszy czas QSO).
- `crates/app`: nowy moduł stanu dyplomów (liczony z `WorkedRow`, bez eQSL), nowy widok okna, `WindowKind::Awards`, menu macOS i menu Windows/Linux, `windows.rs` (osobne okno, poza układami trybu pracy), odświeżanie w `state.rs` razem ze stanem DXCC, teksty pl/en.
- README: opis okna Dyplomy.
- Bez zmian schematu bazy i bez nowych ustawień.
