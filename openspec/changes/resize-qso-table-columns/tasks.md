# Tasks

## 1. Ustawienia i podział szerokości (D1, D2)

- [ ] 1.1 Dodać do `QsoColumns` ręczne szerokości obu okien z metodami odczytu, ustawienia w granicach 40–1000 px i usunięcia; objąć nimi `has_default_columns` i `reset_columns`. Weryfikacja: testy ustawień: plik bez szerokości, zapis i odczyt, niezależność okien, granice, scenariusze „Ukrycie i ponowne pokazanie” i „Przywrócenie szerokości”.
- [ ] 1.2 Sprawdzać szerokości w `Settings::upgraded`. Weryfikacja: test scenariusza „Nieznana kolumna i szerokość poza granicami” z treścią obu wpisów WARN w Dzienniku oraz wartości `NaN`, `inf` i ujemnej, bez utraty innych ustawień.
- [ ] 1.3 Liczyć szerokości w `table_in` z kolumnami stałymi, także dla przewijania w poziomie i paska pionowego; wiersze i nagłówek sięgają prawej krawędzi okna. Weryfikacja: testy podziału: bez stałych jak dotąd, część stałych, wszystkie stałe w szerokim i wąskim oknie; istniejące testy `fit_widths` i tabeli spotów przechodzą bez zmian.

## 2. Przeciąganie krawędzi (D3, D4, D5)

- [ ] 2.1 Dodać widżet uchwytów wokół wiersza nagłówka: strefy chwytu, próg 3 px, ruch poza nagłówkiem, dwuklik i kursor. Weryfikacja: testy zdarzeń myszy na widoku: przeciągnięcie, kliknięcie bez ruchu, dwuklik, dwa kliki na różnych krawędziach, kształt kursora, przewinięta w poziomie tabela.
- [ ] 2.2 Dodać komunikaty i stan przeciągania w `App`, z zapisem ustawień dopiero po puszczeniu przycisku. Weryfikacja: testy `App` scenariuszy „Poszerzenie kolumny”, „Przeciąganie w szerokim oknie”, „Kursor poza nagłówkiem”, „Last QSO bez znaku”, „Przeciągnięcie poza lewą krawędź kolumny” i „Dwuklik na krawędzi”; test, że w trakcie przeciągania ustawienia się nie zmieniają.
- [ ] 2.3 Zachować sortowanie i menu kolumn. Weryfikacja: testy scenariuszy „Przeciągnięcie bez sortowania”, „Kliknięcie krawędzi” i „Prawy przycisk na krawędzi”; istniejące testy menu kolumn przechodzą.
- [ ] 2.4 Kasować przerwane przeciąganie. Weryfikacja: testy `App`: zamknięcie okna z tabelą, zmiana trybu okien, zamknięcie logu i zmiana trybu Standard/Contest w trakcie przeciągania nie zapisują szerokości; test scenariusza „Wymiana w trybie Contest”.
- [ ] 2.5 Dopisać zmianę szerokości w podpowiedzi nagłówka Log (pl i en) oraz w README, w opisie kolumn w części „Ustawienia”. Weryfikacja: opis zgodny ze specyfikacją i nazwami w interfejsie; testy zgodności kluczy przechodzą.

## 3. Sprawdzenie całości

- [ ] 3.1 Sprawdzić ręcznie w uruchomionym programie, na kopii z osobnym katalogiem danych i logiem ze 100 000 QSO z `generate.rs`, w obu trybach okien: płynność przeciągania, przesunięcie krawędzi po puszczeniu w szerokim oknie, kursor, przeciąganie po przewinięciu w poziomie, wszystkie kolumny ustawione ręcznie, zachowanie szerokości po ponownym uruchomieniu. Weryfikacja: wszystkie punkty działają zgodnie ze specyfikacją.
- [ ] 3.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate resize-qso-table-columns --strict`. Weryfikacja: wszystkie trzy przechodzą.

## Workflow follow-up

- Zarchiwizować `add-qso-table-columns` przed archiwizacją tej zmiany, bo delta zmienia jej wymaganie „Przywracanie domyślnych kolumn”.
