# Propozycja: DXCC 0 jako wartość QSO

## Why

W ADIF `DXCC` 0 jest poprawną wartością: stacja na pewno jest poza podmiotem DXCC, np. `/MM`. OxiLog przyjmuje tylko 1–999, więc zero z importu trafia do pól dodatkowych i wygląda w raporcie jak błąd, nie da się go wpisać w Edycji QSO, a przeliczenie DXCC traktuje takie QSO jak brak danych.

## What Changes

- Import ADIF zapisuje `DXCC` 0 w QSO, a raport nie wymienia go jako pola dodatkowego. Eksport zapisuje `DXCC` 0 z wartości QSO.
- W Edycji QSO można wpisać DXCC 0. Zamiast nazwy kraju widać informację „poza podmiotem DXCC”.
- Pusty DXCC oznacza „nie wiadomo”, a 0 „poza podmiotem DXCC”. Przeliczenie DXCC uzupełnia tylko puste.
- DXCC 0 nie jest krajem w dyplomach ani w zawodach.
- `DXCC` 0 z potwierdzenia LoTW zastępuje DXCC w QSO tak jak numer kraju, a numer kraju z LoTW zastępuje 0.

Poza zakresem:

- automatyczne wpisywanie 0 przy zapisie nowego QSO z `/MM` albo `/AM`,
- `MY_DXCC` 0 własnej stacji,
- inne pozycje raportu importu (`N` w `*_QSL_RCVD`, wartości niepoprawne),
- przenoszenie zer z pól dodatkowych w istniejących logach.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `dxcc-data`: znaczenie DXCC 0, wpisywanie w Edycji QSO, przeliczenie i opis przy numerze.
- `adif-exchange`: import i eksport `DXCC` 0.
- `awards`: QSO z DXCC 0 nie liczy się w dyplomie DXCC.
- `contests`: QSO z DXCC 0 w mnożnikach i warunkach dotyczących kraju.
- `qsl-confirmations`: `DXCC` 0 w potwierdzeniach LoTW.

## Impact

- `crates/core`: odczyt rekordu ADIF, walidacja QSO, dane z potwierdzeń LoTW, dane QSO dla zawodów i eksport Cabrillo.
- `crates/app`: Edycja QSO, liczenie dyplomu DXCC, tłumaczenia `pl.ftl` i `en.ftl`.
- Dokumentacja: `docs/schema.md`, `docs/contest-definitions.md`, `docs/review-adif-3.1.8.csv`, `docs/review-schematu-adif.md`.
- Schemat bazy i `docs/sync-api.json` bez zmian: kolumna `dxcc` i API przyjmują 0.
