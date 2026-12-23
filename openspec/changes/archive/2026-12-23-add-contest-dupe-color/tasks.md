# Tasks

## 1. Duplikat w ocenie spotu (D1)

- [x] 1.1 W `contest/state.rs` pole `dupe` w `SpotMark`, liczone przez `is_dupe`, przed sprawdzeniem dozwolonych emisji i punktów. Weryfikacja: testy: duplikat dla reguł „raz”, „na pasmo” i „na pasmo i emisję”; ta sama stacja na innym paśmie i w innej emisji nie jest duplikatem; spot DIGI po QSO w emisji cyfrowej jest duplikatem; stacja za 0 punktów i w niedozwolonej emisji nie jest; duplikat ma `points` i `multiplier` równe `false`.

## 2. Wygląd (D2–D5)

- [x] 2.1 Szary w `style.rs` dla obu wyglądów. Weryfikacja: test kontrastu co najmniej 3:1 z tłem okna i wierszami Clustera: zwykłym, naprzemiennym i zaznaczonym, oraz różnicy od zwykłego koloru tekstu.
- [x] 2.2 Struktura zamiast pary w `cluster_spot_marks` i szary znak duplikatu w Clusterze. Weryfikacja: testy na `App`: scenariusze wymagania „Oznaczenia spotów w trybie Contest”; w trybie Standard duplikat nigdy nie jest ustawiony.
- [x] 2.3 Szary podpis z „✓” na Band Mapie, także przy starym i zaznaczonym spocie. Weryfikacja: testy: scenariusze „Duplikat”, „Ta sama stacja na innym paśmie”, „Stacja bez punktów spoza logu”, „Oznaczenie po zapisie i usunięciu QSO”, „Stary i zaznaczony duplikat” i „Tryb Standard”; stacje szare to dokładnie te, które pomija skok.
- [x] 2.4 README (część „DX Cluster”, kolory w zawodach) i opis modułu `bandmap.rs`. Weryfikacja: opis zgodny ze specyfikacją; zdanie, że duplikat nie ma oznaczenia, usunięte.

## 3. Sprawdzenie całości

- [x] 3.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-contest-dupe-color --strict` bez błędów.
- [x] 3.2 Ręcznie na kopii danych, w jasnym i ciemnym wyglądzie: na Band Mapie obok siebie duplikat, stary duplikat, stary zwykły spot, stacja za 0 punktów i nowy mnożnik; duplikat w Clusterze, także zaznaczony; zapis QSO zmienia czerwony podpis na szary z „✓”. Weryfikacja: opisany wynik każdego punktu.
