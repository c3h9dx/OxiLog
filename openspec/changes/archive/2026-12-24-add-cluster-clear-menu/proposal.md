# Propozycja: czyszczenie spotów w oknie Cluster

## Why

Lista w oknie Cluster zapełnia się spotami, które znikają dopiero po 60 minutach. Operator nie może zacząć od pustej listy, np. po zmianie pasma albo przed zawodami. Band Mapa ma już takie menu, a okno Cluster nie.

## What Changes

- Prawy przycisk myszy na tabeli spotów otwiera menu podręczne z jednym poleceniem **Wyczyść wszystkie spoty**.
- Polecenie usuwa wszystkie spoty, które program ma w tej chwili: ze wszystkich pasm i źródeł, także ukryte filtrem. Znikają więc również z Band Mapy, a okno DX-pedition traci oparte na nich wyróżnienia.
- Po czyszczeniu lista zapełnia się od nowa. Odpowiedź na `sh/dx` może przywrócić usunięte spoty, także na Band Mapie, na której wcześniej były wyczyszczone.
- Czyszczenie z menu Band Mapy działa jak dotąd: ukrywa spoty tylko na skali.

Poza zakresem: polecenie „Wyczyść starsze niż 15 min” w oknie Cluster, czyszczenie tylko widocznych spotów lub jednego pasma, usuwanie pojedynczego spotu, cofanie czyszczenia i czyszczenie konsoli.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `dx-cluster`: menu podręczne tabeli spotów i czyszczenie wszystkich spotów.
- `band-map`: ten sam spot może wrócić na skalę po wyczyszczeniu spotów w oknie Cluster.

## Impact

- **Rdzeń** (`crates/core`): czyszczenie listy spotów w `spot.rs`.
- **Program** (`crates/app`): menu w `cluster_view.rs`, komunikaty, stan i Esc w `app.rs`, teksty w `pl.ftl` i `en.ftl`.
- **Baza, ustawienia i zależności:** bez zmian. Lista spotów nie jest zapisywana na dysk.
- **Dokumentacja:** `README.md`, część „DX Cluster”.
- Otwarte zmiany `truncate-cluster-columns` i `improve-cluster-and-radio-settings` też dotyczą `cluster_view.rs`, ale ich wymagania się z tą zmianą nie pokrywają.
