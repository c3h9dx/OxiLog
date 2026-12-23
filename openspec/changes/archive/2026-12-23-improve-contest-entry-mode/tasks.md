# Tasks

## 1. Emisje w definicji zawodów (D4)

- [x] 1.1 W `crates/core/src/contest.rs` pole `modes` opcjonalne, pusta lista dopuszcza każdą emisję. Weryfikacja: testy definicji bez pola i z pustą listą, wyniku zawodów dla CW i FT8 oraz odmowy zapisu bez emisji; istniejące testy emisji ogólnej przechodzą.
- [x] 1.2 `docs/contest-definitions.md`: tabela pól, opis `modes` i tekst błędu wymaganych pól. Weryfikacja: opis zgodny z komunikatem programu i specyfikacją.

## 2. Emisja, RST i pasmo w New QSO (D1, D2, D3, D7, D8)

- [x] 2.1 Metoda listy emisji zawodów i komunikat wyboru emisji ustawiający filtr. Weryfikacja: testy na `App`: „Emisje zawodów”, „Zawody bez podanych emisji”, „Wstęga z radia”, „Wybór emisji”, „Zmiana emisji w radiu”, „Kliknięcie spotu”, „Wejście w zawody”.
- [x] 2.2 Emisje zawodów na liście i w filtrze Band Mapy oraz kasowanie filtra spoza listy. Weryfikacja: testy „PSK w PGA-DIGI”, „Wyjście z zawodów”, zmiana zawodów i „Ponowne uruchomienie w zawodach”; istniejące testy filtra przechodzą.
- [x] 2.3 Pasmo z częstotliwości w Contest i odmowa zapisu bez częstotliwości. Weryfikacja: testy „Pasmo zapisanego QSO”, „Skasowana częstotliwość” z wpisem ERROR, „Pasmo wpisane w układzie Standard”, duplikat po zmianie samej częstotliwości; test układu Standard: QSO z samym pasmem nadal się zapisuje.
- [x] 2.4 Polecenie `RigCommand::Mode` w obu rodzajach połączenia i wysyłanie go przy wyborze z listy. Weryfikacja: test `rigctld` na istniejącym fałszywym serwerze (tylko polecenie emisji, bez częstotliwości), test połączenia bezpośredniego oraz testy na `App` z kanałem poleceń: „Przejście na SSB”, „Radio już w wybranej emisji”, „Emisja cyfrowa”, „Wybór bez radia”, „Radio nie przyjmuje emisji”.
- [x] 2.5 Domyślny RST po zmianie emisji. Weryfikacja: testy „Przejście z CW na SSB”, „Raport wpisany ręcznie”, „Zmiana emisji w radiu” (RST), „Zmiana wstęgi”, pusty RST oraz istniejący test „Raporty po zapisie”; w układzie Standard RST się nie zmienia.

## 3. Układ formularza (D5)

- [x] 3.1 W `ui.rs` lista emisji zamiast pola tekstowego, bez pola pasma, z nowym czwartym wierszem. Weryfikacja: test rysowania formularza Contest przechodzi; układ i lista sprawdzone na zrzucie okna.
- [x] 3.2 README: „Układ Contest w New QSO” (wiersze, lista emisji, emisja radia, RST po zmianie emisji, pasmo z częstotliwości, filtr Band Mapy), opis karty Emisje i filtra Band Mapy. Weryfikacja: opis zgodny ze specyfikacją.

## 4. Sprawdzenie całości

- [x] 4.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate improve-contest-entry-mode --strict` bez błędów.
- [x] 4.2 Ręcznie w programie na kopii danych, w SP DX i PGA-DIGI, w trybie jednookienkowym i wielookienkowym: wybór emisji z listy przy otwartej Band Mapie i połączonym radiu, zapis QSO po zmianie częstotliwości, wyjście z zawodów. Weryfikacja: filtr, emisja radia, RST, pasmo w logu i układ wierszy zgodne ze specyfikacją.
