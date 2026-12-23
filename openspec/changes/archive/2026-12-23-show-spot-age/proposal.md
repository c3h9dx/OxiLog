# Proposal

## Why

Okno Cluster pokazuje czas UTC spotu, więc operator musi sam policzyć, jak dawno stacja była słyszana. Przy wyborze stacji liczy się wiek spotu, a nie godzina.

## What Changes

- Pierwsza kolumna tabeli spotów w oknie Cluster pokazuje wiek spotu w minutach, np. „5 min”, zamiast czasu UTC. Dotyczy to też spotów z WSJT-X.
- Spot młodszy niż minuta ma w tej kolumnie „Teraz” (po angielsku „Now”).
- Nagłówek kolumny zmienia się z „UTC” na „Wiek” (po angielsku „Age”).
- Wiek w otwartym oknie rośnie sam, także gdy nie przychodzą nowe spoty.

Poza zakresem: Band Mapa, która nie pokazuje czasu spotu, kolejność i limit wieku spotów oraz linie w konsoli clustera.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `dx-cluster`: tabela spotów pokazuje wiek spotu zamiast czasu UTC.

## Impact

- **Program** (`crates/app/src/cluster_view.rs`, `app.rs`): treść kolumny i częstsze odświeżanie.
- **Teksty interfejsu** (`pl.ftl`, `en.ftl`): nagłówek, „Teraz” i minuty.
- **README:** opis spotów w sekcjach DX Cluster i WSJT-X.
- **Rdzeń, baza, ustawienia i zależności:** bez zmian.
