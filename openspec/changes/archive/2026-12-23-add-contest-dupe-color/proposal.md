# Proposal

## Why

W trybie Contest stacja, która jest już w logu, wygląda na Band Mapie i w Clusterze tak samo jak stacja warta 0 punktów albo w emisji niedozwolonej w zawodach: ma zwykły kolor tekstu. Operator nie widzi, czy stację już zrobił, czy zawody jej nie liczą.

## What Changes

- Na Band Mapie w trybie Contest podpis duplikatu jest szary i ma za znakiem „✓”, np. „DL1ABC ✓”. „✓” odróżnia duplikat od zwykłego starego spotu, który też jest blady.
- W oknie Cluster w trybie Contest znak duplikatu jest szary, bez „✓”, bo tabela nie wygasza starych spotów.
- Duplikat to stacja, którą pomija skok po stacjach: według reguły aktywnych zawodów (raz, na pasmo albo na pasmo i emisję) i QSO aktywnego profilu.
- Czerwony, zielona ramka, zielony wiersz i skok po stacjach zostają bez zmian. Tryb Standard zostaje bez zmian.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `band-map`: wygląd duplikatu wśród kolorów Band Mapy w trybie Contest.
- `dx-cluster`: wygląd duplikatu wśród oznaczeń spotów w trybie Contest.

## Impact

- `crates/core/src/contest/state.rs`: ocena spotu mówi też, czy stacja jest duplikatem.
- `crates/app/src`: `cluster_view.rs`, `bandmap.rs`, `style.rs`, testy w `app.rs`.
- `README.md`: opis kolorów w zawodach.
- Ustawienia, baza, tłumaczenia, zależności i Dziennik bez zmian. Zmiana dotyczy tylko wyglądu, więc nie dodaje wpisów w Dzienniku.
- Zmiana opiera się na wymaganiach z `add-band-segments`. Tę zmianę trzeba zarchiwizować wcześniej.
