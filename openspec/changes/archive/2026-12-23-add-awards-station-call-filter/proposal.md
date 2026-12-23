# Propozycja: mój znak w oknie Dyplomy

## Why

Okno Dyplomy liczy razem wszystkie QSO z logu, także zrobione pod różnymi własnymi znakami. Operator, który ma w logu kilka znaków, nie widzi postępu osobno dla żadnego z nich.

## What Changes

- **Lista „Mój znak”:** nad listą dyplomów pojawi się lista rozwijana z pozycją „wszystkie” i własnymi znakami z QSO w logu.
- **Przeliczenie dyplomów:** po wyborze znaku wszystkie dyplomy, ich liczniki, tabele, podsumowania i mapa VUCC obejmują tylko QSO zrobione pod tym znakiem.
- **Znak QSO:** pochodzi z Profilu QSO, a w QSO bez profilu ze znaku stacji zapisanego w QSO. Gdy import nadpisał znak w QSO z profilem, liczy się znak nadpisany.
- **Okno Łączności dyplomu:** dostaje filtr własnego znaku, ustawiany razem z podmiotem, żeby lista zgadzała się z liczbami w oknie Dyplomy.
- Poza zakresem: wybór kilku znaków naraz, łączenie wariantów znaku (SP8ABC i SP8ABC/P), okno DXCC, oznaczenia spotów, eksport SOTA i zapamiętanie wyboru po ponownym uruchomieniu.

## Capabilities

### New Capabilities

### Modified Capabilities

- `awards`: wybór własnego znaku i liczenie dyplomów z QSO tego znaku.
- `award-contacts`: filtr własnego znaku w oknie Łączności dyplomu.

## Impact

- `crates/core`: znak stacji w zestawieniu do dyplomów i w danych VUCC; bez zmian w bazie.
- `crates/app`: wybór znaku w `awards_view.rs`, liczenie w `awards.rs` i `state.rs`, filtr w `listview.rs`, teksty pl/en.
- `README.md` i `docs/awards.md`: opis wyboru znaku.
- Zależność: wdrożyć i zarchiwizować po `add-award-contacts-window`, które tworzy okno Łączności dyplomu.
