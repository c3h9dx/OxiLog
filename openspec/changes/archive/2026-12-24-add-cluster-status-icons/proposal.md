# Propozycja: ikonki stanu połączenia w oknie Cluster

## Why

Stan połączenia jest w oknie Cluster napisem obok nazwy serwera. „brak połączenia, ponawiam” zajmuje więcej miejsca niż sama nazwa, więc już przy kilku serwerach pasek trzeba przewijać.

## What Changes

- **Ikonka zamiast napisu:** pełna zielona kropka dla połączonego serwera, pusty pomarańczowy okrąg w trakcie łączenia i czerwony trójkąt z „!”, gdy połączenia brak i program je ponawia. Wyłączony serwer nie ma ikonki, bo mówi o tym puste pole wyboru.
- **Dymek** nad ikonką podaje stan słowami.
- **Stałe miejsce na ikonkę:** zmiana stanu nie przesuwa nazw serwerów.
- Poza zakresem: animacja łączenia, zastąpienie pola wyboru ikonką, ikonki na karcie Cluster w Ustawieniach, stan WSJT-X i stan radia w pasku stanu.

## Capabilities

### New Capabilities

### Modified Capabilities

- `dx-cluster`: stan połączenia serwera pokazywany ikonką z dymkiem.

## Impact

- `crates/app`: `cluster_view.rs`, `style.rs`, tłumaczenia pl i en (bez napisu „rozłączony”); README.
- Bez zmian w `crates/core`, bazie, ustawieniach, zależnościach i połączeniach z serwerami. Wpisy w Dzienniku zostają takie same.
