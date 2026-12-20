# Propozycja: Dyplomy WAZ, WAC i WAS

## Why

Okno Dyplomy ma z list zamkniętych tylko DXCC. CQ WAZ (strefy CQ), WAC (kontynenty) i WAS (stany USA) to kolejne podstawowe dyplomy z zamkniętą, krótką listą podmiotów. Dane są w QSO (`cqz`, `cont`, `state`). Każdy z tych dyplomów ma jednak własną pulę podmiotów i własne reguły potwierdzeń (`docs/dyplomy_krotkofalarskie.md`), więc wymaga osobnej definicji, a nie wspólnego silnika.

## What Changes

- Nowe dyplomy w oknie Dyplomy jako statystyki logu w stylu DXCC: macierz pasm z literami C/D/P w kolorach stanu, przełącznik grupy emisji jako filtr, ukrycie nierobionych, szukanie, podsumowanie wkd/cfd i legenda.
  - **WAZ:** kolumna Strefa, 40 stref CQ z pola `cqz`, na liście „zrobione / 40”.
  - **WAC:** kolumny Kod i Kontynent, 6 kontynentów (AF, AS, EU, NA, OC, SA) z pola `cont`. Antarktyda (AN) jest poza pulą i nie ma wiersza. Na liście „zrobione / 6”.
  - **WAS:** kolumny Kod i Stan, 50 stanów z pola `state`, tylko dla QSO z USA, Alaską i Hawajami (DXCC 291, 6, 110). DC liczy się jako MD. Na liście „zrobione / 50”. W nagłówku licznik „QSO z USA bez stanu”.
- Kolejność na liście: DXCC, WAZ, WAC, WAS, SOTA, POTA, WWFF, IOTA.
- Pasma WAZ, WAC i WAS od 160M do 6M, plus pasma z logu spoza zestawu.
- Reguła potwierdzenia zależy od dyplomu. WAZ liczy LoTW, kartę i eQSL. Pozostałe dyplomy, w tym WAC według ścieżki ARRL, liczą LoTW i kartę. Szczegóły każdego dyplomu mają w nagłówku wiersz „Potwierdzenia: …” z tą regułą.
- Zestawienie z rdzenia dostaje kontynent i stan korespondenta.
- Nowy dokument `docs/awards.md` opisuje, jak program liczy każdy dyplom.

Poza zakresem, w zmianie „postęp do dyplomu”:
- wyjątki dotyczące kwalifikacji QSO: 60M, satelity, EME, RTTY i SSTV w WAZ, daty graniczne;
- kategorie, progi i ścieżki zgłoszenia (np. WAC przez WIA).

## Capabilities

### New Capabilities
<!-- brak -->

### Modified Capabilities
- `awards`:
  - lista dyplomów rozszerzona o WAZ, WAC i WAS, z nową kolejnością;
  - zestawy pasm nowych dyplomów;
  - reguła potwierdzenia zależna od dyplomu, z eQSL w WAZ, wraz z nagłówkiem „Potwierdzenia”;
  - tabele WAZ, WAC i WAS.

## Impact

- `crates/core`: `WorkedRow` (pola `cont`, `state`) i zapytanie `worked_summary()` w `store.rs`. Bez zmian schematu bazy.
- `crates/app/src/awards.rs`: definicje dyplomów zamkniętych (WAZ, WAC, WAS) obok DXCC, reguła potwierdzenia per dyplom, lista 50 stanów, licznik QSO z USA bez stanu.
- `crates/app/src/awards_view.rs`: szczegóły WAZ, WAC i WAS, nagłówek potwierdzeń wszystkich dyplomów.
- `crates/app/src/dxcc_state.rs`: `worked_row` z kontynentem i stanem.
- Teksty pl/en, README (sekcja Dyplomy), nowy `docs/awards.md`.
- Zależności: zmiana korzysta z liter C/D/P, legendy i układu listy z `add-reference-awards`, więc jest wdrażana po niej. Delta modyfikuje wymagania z `add-awards` i `add-reference-awards`, więc archiwizujemy kolejno: `add-awards`, `add-reference-awards`, ta zmiana.
