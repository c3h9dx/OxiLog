# Proposal

## Why

Regulaminy PGA-TEST i PGA-DIGI wymagają grupy kontrolnej bez odstępu, np. `001EL09`. Program łączy składniki wymiany odstępem, więc zgłoszenie Cabrillo z tych zawodów miałoby `001 EL09`, a dodatkowy odstęp przesuwa kolumny wiersza `QSO:`. Tych zawodów nie da się dziś poprawnie obsłużyć samym plikiem definicji.

## What Changes

- We wszystkich zawodach z numerem operator może wpisać grupę bez odstępu: `004ACC` i `4ACC` znaczą to samo co `004 ACC`.
- Definicja zawodów może określić, że grupę kontrolną pisze się łącznie. Dotyczy to tylko zapisu: Cabrillo, własnej grupy w New QSO i makra `{EXCH}`.
- Pole własnej grupy pokazuje we wszystkich zawodach to, co nadaje `{EXCH}`, czyli numer z zerami (`004`).
- Pole wymiany może mieć wzór, np. `AA99` dla kodu gminy.
- Odebrany kod gminy trafia także do `CNTY`, a własny pochodzi z powiatu w profilu stacji (`MY_CNTY`).
- Definicja może podać wersję Cabrillo (PGA: 2.0) i oznaczenia emisji cyfrowych (PGA-DIGI: `RY` dla RTTY i PSK).
- Zawody bez mnożników mają wynik równy sumie punktów. Dziś taki wynik wynosi 0.
- W paczce programu są dwie nowe definicje: PGA-TEST i PGA-DIGI.
- Definicja SP DX dostaje `CONTEST_ID` z listy ADIF: `SPDXContest` zamiast `SP-DX`.

Poza identyfikatorem SP DX obecne definicje zostają bez zmian. Ich wymiana ma poza raportem jeden składnik, więc odstęp w grupie w nich nie występuje, a porównanie z regulaminami nie wykazało innych błędów (design, „Przegląd istniejących definicji”).

Poza zakresem są dyplomy PGA i SPPA oraz sprawdzanie kodu z listą gmin.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `contests`: grupa pisana łącznie, wzór wartości, pole ADIF powiatu, definicje PGA-TEST i PGA-DIGI, identyfikatory z listy ADIF.
- `qso-entry`: wpis grupy bez odstępu i jeden zapis własnej grupy w polu i w `{EXCH}`.
- `qso-logging`: odebrany kod gminy w `CNTY`.
- `contest-scoring`: wynik zawodów bez mnożników.
- `cabrillo-export`: wersja formatu, oznaczenia emisji i grupa bez odstępu.

## Impact

- `crates/core/src/contest.rs`, `contest/group.rs`, `contest/state.rs`, `cabrillo.rs`.
- `crates/app/src/contest_entry.rs`, `contest_app.rs`, `app.rs`, `ui.rs` i tłumaczenia `pl.ftl`, `en.ftl`.
- `contests/pga-test.ron`, `contests/pga-digi.ron`, `contests/spdxcontest.ron`, `contests/README.md`, `docs/contest-definitions.md`, `README.md`.
- Schemat bazy, zależności i skrypty paczek bez zmian.
