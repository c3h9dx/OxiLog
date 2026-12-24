# Propozycja: skalowanie Mapy przy zmianie rozmiaru

## Why

Zmiana rozmiaru okna z otwartą Mapą jest wyraźnie mniej płynna niż bez niej. Program przy każdym kroku liczy od nowa kształty wszystkich lądów i granic, choć zmienia się tylko ich skala.

## What Changes

- **Gotowy podkład:** w trakcie zmiany rozmiaru program skaluje raz policzony rysunek świata zamiast liczyć go od nowa.
- **Dokładny podkład po zakończeniu:** gdy rozmiar przestaje się zmieniać, podkład jest rysowany jeszcze raz w docelowym rozmiarze, więc granice mają właściwą grubość.
- **Bez zmian:** noc, trasy, znaczniki i napisy są zawsze rysowane dokładnie, a zmiana motywu od razu odświeża podkład.
- Poza zakresem: mapa VUCC w oknie Dyplomy, przybliżanie Mapy, ustawienia kompilacji.

## Capabilities

### New Capabilities

### Modified Capabilities

- `map-view`: wygląd Mapy w trakcie zmiany jej rozmiaru i po niej.

## Impact

- `crates/app`: nowy widżet podkładu, a w `map.rs` podział rysowania na podkład i nakładki.
- Bez zmian w `crates/core`, bazie, ustawieniach i zależnościach. Zmiana dotyczy tylko rysowania, więc nie dodaje wpisów do Dziennika.
