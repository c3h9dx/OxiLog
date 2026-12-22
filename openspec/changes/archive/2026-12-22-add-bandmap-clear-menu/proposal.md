# Proposal

## Why

Przy dużym ruchu w clusterze Band Mapa zapełnia się podpisami stacji, których już nie ma na paśmie, a spoty znikają dopiero po 60 minutach. Operator nie ma dziś sposobu, żeby oczyścić skalę i widzieć tylko to, co przyszło od tej chwili.

## What Changes

- Prawy przycisk myszy na skali Band Mapy otwiera menu podręczne z dwoma poleceniami:
  - **Wyczyść starsze niż 15 min** dla bieżącego pasma: usuwa ze skali spoty, które są dziś rysowane bledziej.
  - **Wyczyść wszystkie pasma**: usuwa z Band Mapy wszystkie spoty, które program ma w tej chwili.
- Czyszczenie dotyczy tylko Band Mapy. Okno Cluster nadal pokazuje wszystkie spoty, a wyróżnienia w oknie DX-pedition się nie zmieniają.
- Wyczyszczona stacja wraca na skalę, gdy przyjdzie jej nowszy spot.

Poza zakresem: usuwanie pojedynczego spotu, czyszczenie całego bieżącego pasma jednym poleceniem, czyszczenie listy w oknie Cluster, zmiana progu 15 minut, cofanie czyszczenia i menu podręczne w innych oknach.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `band-map`: nowe menu podręczne i czyszczenie spotów z Band Mapy; wymaganie „Spoty na skali” dostaje wyjątek dla spotów wyczyszczonych.

## Impact

- **Program** (`crates/app`): wybór spotów, obsługa prawego przycisku i menu w `bandmap.rs`; komunikaty, stan i Esc w `app.rs`; teksty w `pl.ftl` i `en.ftl`.
- **Rdzeń, baza, ustawienia i zależności:** bez zmian. Czyszczenie nie jest zapisywane, tak jak sama lista spotów.
- **Dokumentacja:** `README.md`, część „DX Cluster”.
- Otwarta zmiana `add-station-presence` dodaje do `band-map` własne wymaganie o lewej stronie skali i nie zmienia wymagań z tej propozycji.
