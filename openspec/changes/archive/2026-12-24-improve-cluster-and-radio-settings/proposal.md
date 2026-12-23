# Propozycja: lista serwerów i wybór radia w Ustawieniach

## Why

Na karcie Cluster pola serwera pojawiają się dopiero po jego wybraniu, pod listą, a pod nimi jest jeszcze WSJT-X, do którego trzeba przewijać. Na karcie Radio model wybiera się w trzech osobnych elementach: opisie wybranego modelu, polu wyszukiwania i liście najwyżej 12 wyników.

## What Changes

- **Karta Cluster jak Profile QSO:** po lewej lista serwerów i dodawanie serwera, po prawej pola wybranego. Po wejściu na kartę od razu widać pola pierwszego serwera. Zmiany nadal działają od razu, bez przycisku zapisu.
- **WSJT-X na karcie Ogólne:** włączenie, port i stan nasłuchu przechodzą tam z karty Cluster.
- **Jedno pole modelu radia:** pokazuje wybrany model, a po kliknięciu rozwija listę wszystkich modeli Hamlib, którą zawęża wpisywany tekst.
- **Osobne okno Ustawień:** większe marginesy po bokach i na dole, nieaktywne przyciski minimalizacji i powiększania na pasku tytułu (wyjątki dla macOS i Linuksa w projekcie).
- Poza zakresem: stan połączenia i łączenie z serwerem na karcie Cluster, wybór portu szeregowego, działanie WSJT-X i połączeń z radiem.

## Capabilities

### New Capabilities

### Modified Capabilities

- `app-settings`: marginesy i pasek tytułu osobnego okna Ustawień.
- `dx-cluster`: lista i pola serwera obok siebie na karcie Cluster.
- `wsjt-x-integration`: miejsce ustawień WSJT-X.
- `rig-control`: wybór modelu radia w jednym polu z listą i wyszukiwaniem.

## Impact

- `crates/app`: `cluster_view.rs`, `ui.rs`, `app.rs`, `hamlib.rs`, `style.rs`, tłumaczenia pl i en; README.
- Bez zmian w `crates/core`, bazie, pliku ustawień i zależnościach. Zmienia się tylko układ kart, więc nie ma nowych wpisów w Dzienniku.
- Zmiana korzysta z układu kart z `reorganize-settings-tabs`.
