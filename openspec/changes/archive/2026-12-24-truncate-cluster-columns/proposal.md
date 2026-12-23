# Propozycja: skracanie tekstu i pełna szerokość tabeli Clustera

## Why

W wąskim oknie Cluster tekst dłuższy niż kolumna, np. nazwy kilku serwerów, przechodzi do drugiej linii. Wiersz ma stałą wysokość, więc druga linia jest obcięta albo niewidoczna: psuje to wygląd i nie widać, że czegoś brakuje.

Tabela nie sięga też prawej krawędzi okna, choć wymaga tego specyfikacja: zostaje pusty pas 12 px, a pionowy pasek przewijania zasłania koniec kolumny serwera.

## What Changes

- **Jedna linia w komórce:** tekst w tabeli spotów nie przechodzi do nowej linii.
- **Wielokropek:** tekst, który się nie mieści, jest skrócony i kończy się znakiem „…”. Dotyczy wszystkich kolumn i nagłówków.
- **Pełny tekst wraca po poszerzeniu okna**, a skrócenie nie zmienia danych spotu wpisywanych do New QSO.
- **Pełna szerokość:** tabela spotów zajmuje całą szerokość okna. Miejsce na pionowy pasek jest odejmowane tylko wtedy, gdy pasek jest potrzebny, a pasek nie zasłania tekstu.
- Poza zakresem: zwężanie kolumn poniżej podstawowych szerokości, zmiana szerokości kolumn przeciąganiem, dymek z pełnym tekstem, pasek serwerów i konsola w oknie Cluster oraz inne tabele. Log i Last QSO nie zawijają tekstu już dziś, ale ucinają go bez „…”.

## Capabilities

### New Capabilities

### Modified Capabilities

- `dx-cluster`: tekst komórek i nagłówków tabeli spotów w jednej linii, skracany wielokropkiem; miejsce pionowego paska przewijania.

## Impact

- `crates/app`: nowy widżet tekstu z wielokropkiem i jego użycie w `cluster_view.rs`; obliczanie miejsca na paski przewijania wspólne z tabelą QSO (`table.rs`).
- `README.md`: opis tabeli w części „DX Cluster”.
- Bez zmian w `crates/core`, bazie, ustawieniach i zależnościach. Zmiana dotyczy tylko wyglądu, więc nie dodaje wpisów do Dziennika.
