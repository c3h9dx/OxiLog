# Zadania

## 1. Skracanie tekstu

- [x] 1.1 Dodać `shorten` w `crates/app/src/ellipsis.rs` (D2). Weryfikacja: testy tekstu krótszego, równego szerokości i dłuższego, pustego, z polskimi znakami, ze spacją przed miejscem cięcia i szerokości mniejszej niż „…”.
- [x] 1.2 Dodać widżet ze stanem i kolorem ze stylu (D1). Weryfikacja: testy układu: jedna linia, szerokość w granicach kolumny, pełny tekst po poszerzeniu, nowa treść przy tej samej szerokości i brak ponownego pomiaru bez zmian.

## 2. Tabela spotów

- [x] 2.1 Użyć widżetu w komórkach i nagłówkach tabeli w `cluster_view.rs` (D3). Weryfikacja: testy „Kilka serwerów w wąskiej kolumnie”, „Długi komentarz”, „Poszerzenie okna” i „Skrócony znak”; istniejące testy Clustera przechodzą, a nagłówki pl/en mieszczą się bez „…” w podstawowych szerokościach.
- [x] 2.2 Wydzielić obliczanie miejsca na paski z `table.rs` i użyć go w tabeli spotów (D4). Weryfikacja: testy układu „Kilka spotów” i „Długa lista spotów”, wąskiego okna z przewijaniem do kolumny serwera i pionowego paska wymuszonego przez poziomy; istniejące testy tabel Log i Last QSO przechodzą bez zmian oczekiwań.
- [x] 2.3 Dopisać w `README.md`, w części „DX Cluster”, że za długi tekst kończy się „…”. Weryfikacja: opis zgadza się ze specyfikacją.

## 3. Sprawdzenie całości

- [x] 3.1 Sprawdzić ręcznie okno Cluster w wąskim i szerokim rozmiarze, w obu motywach i obu trybach okien, z kolorami nowości i zaznaczonym spotem. Weryfikacja: żaden tekst nie ma drugiej linii, kolory są takie jak przed zmianą, tabela sięga prawej krawędzi okna przy kilku i przy wielu spotach, a przewijanie i zmiana rozmiaru okna są płynne.
- [x] 3.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate truncate-cluster-columns --strict`. Weryfikacja: wszystkie trzy przechodzą.
