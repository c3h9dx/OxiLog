# Zadania

## 1. Filtr podmiotu

- [x] 1.1 Wydzielić reguły podmiotu dyplomów z listą zamkniętą i referencyjnych do funkcji na samych polach (D2). Weryfikacja: istniejące testy `awards.rs` przechodzą bez zmian oczekiwań.
- [x] 1.2 Dodać pasmo obowiązujące do filtra i do listy pasm (D3). Weryfikacja: test „QSO bez zapisanego pasma” i test filtra pasma okna Log.
- [x] 1.3 Dodać `Subject` do `Filter` dla wszystkich dyplomów i VUCC (D1, D4). Weryfikacja: testy scenariuszy „Wszystkie łączności z krajem”, „Kraj na paśmie”, „Dystrykt Kolumbii w WAS”, „Kilka parków w jednym QSO”, „Lokator na 2M”, „Lokator przez satelitę”, „Lokator graniczny” oraz test zgodności listy z dyplomem z D2.

## 2. Okno

- [x] 2.1 Dodać `QsoTable::Award` z kolumnami i szerokościami w ustawieniach oraz sprawdzaniem przy starcie (D7). Weryfikacja: testy starszego pliku ustawień, „Niezależne kolumny”, „Nieznana kolumna w pliku ustawień” z treścią wpisu WARN i błędnej szerokości.
- [x] 2.2 Dodać parametr tabeli do komunikatów filtrów i sortowania oraz stan nowej listy (D5, D6). Weryfikacja: testy „Zawężenie listy”, „Zmiana pasma”, „Czyszczenie filtrów”, sortowania niezależnego od okna Log i „Wybór podmiotu w zawodach”; istniejące testy okna Log i trybu Contest przechodzą.
- [x] 2.3 Dodać `WindowKind::AwardContacts` z paskiem filtrów, podmiotem, tabelą i menu kolumn, z tekstami pl/en (D8). Weryfikacja: testy w obu trybach okien: osobne okno systemowe, brak w menu, „Łączności dyplomu niezależne od trybu pracy”, „Ponowne uruchomienie”, „Inny log”, menu kolumn i zmiana szerokości w nowym oknie.
- [x] 2.4 Odświeżać listę po zmianach QSO, tylko przy otwartym oknie. Weryfikacja: test „Zmiana kraju w Edycji QSO” oraz testy zapisu i usunięcia QSO.
- [x] 2.5 Przenosić na wierzch okno z Edycją QSO (D11). Weryfikacja: test, że dwuklik QSO w nowym oknie otwiera Edycję i w trybie jednookienkowym daje fokus oknu głównemu.

## 3. Otwieranie z Dyplomów

- [x] 3.1 Dodać kliknięcie opisu i dwuklik na literach w tabelach dyplomów z listą zamkniętą i referencyjnych (D9). Weryfikacja: testy zdarzeń myszy na widoku: „Kliknięcie kraju”, „Dwuklik na literach pasma”, „Referencja SOTA”, „Podmiot bez łączności”, „Podmiot niewidoczny w wybranej grupie emisji”, pojedyncze kliknięcie liter, „Kolejny podmiot” i „Nowy wybór czyści filtry”.
- [x] 3.2 Dodać dwuklik na lokatorze na mapie i na liście VUCC (D10). Weryfikacja: testy „Lokator na mapie”, „Lokator na liście”, „Przesunięcie mapy”, „Powrót do całości”, „Dwuklik na zrobionym lokatorze” i trafienia w powiększone pole na mapie świata.
- [x] 3.3 Opisać okno w `README.md` (Dyplomy, kolumny tabel) i regułę listy w `docs/awards.md`. Weryfikacja: opis obejmuje oba gesty, dwuklik na mapie VUCC, filtr podmiotu i zapis kolumn.

## 4. Sprawdzenie całości

- [x] 4.1 Sprawdzić ręcznie na kopii z osobnym katalogiem danych i logiem ze 100 000 QSO, w obu trybach okien: otwieranie z tabel i z VUCC, okno na wierzchu przy kolejnym wyborze, Edycja QSO w trybie jednookienkowym, położenie po ponownym uruchomieniu; zmierzyć czas wyboru podmiotu. Weryfikacja: wszystkie punkty działają zgodnie ze specyfikacją, a wybór trwa poniżej 0,5 s.
- [x] 4.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-award-contacts-window --strict`. Weryfikacja: wszystkie trzy przechodzą.
