# Tasks

## 1. Wiersz listy w rdzeniu (D2)

- [x] 1.1 Rozszerzyć `QsoRow`, `row_select` i `read_row` o wszystkie pola do wyboru, ze wspólnymi polami stacji i maską nadpisań dla 16 pól; dostosować obecnych użytkowników wiersza. Weryfikacja: test rdzenia, że wiersz QSO z wypełnionymi wszystkimi polami ma te same wartości i nadpisania co pełne `Qso`, osobno dla QSO z profilem, z nadpisaniami i bez profilu; istniejące testy listy i zawodów przechodzą.
- [x] 1.2 Zapewnić odświeżenie wierszy po zmianie profilu, potwierdzeń i stanów wysłania. Weryfikacja: test `App` scenariusza „Zmiana pola w profilu” oraz testy, że edycja QSO, pobranie potwierdzeń i wysyłka zmieniają wartości w wierszu.

## 2. Kolumny i ustawienia (D1, D3)

- [x] 2.1 Zmienić `SortColumn` na `Column` z 58 kolumnami, grupami, nazwami do pliku ustawień i sortowaniem. Weryfikacja: testy: nazwy są niepowtarzalne, każde pole z `STATION_FIELDS` ma kolumnę, 14 domyślnych kolumn Log ma dotychczasową kolejność, scenariusz „Sortowanie według mocy” i sortowanie według dat potwierdzeń.
- [x] 2.2 Dodać do `Settings` wybór kolumn obu okien z wartościami domyślnymi, metodami odczytu, zmiany i przywracania oraz kontrolą w `upgraded`. Weryfikacja: testy ustawień: plik bez sekcji i z jednym oknem, zapis i odczyt, niezależność okien, ochrona ostatniej kolumny, scenariusze „Nieznana kolumna w pliku ustawień” (z treścią wpisu WARN) i „Pusty wybór w pliku ustawień”.

## 3. Tabela (D1, D5, D7)

- [x] 3.1 Budować nagłówki, szerokości i komórki z listy widocznych kolumn; `fit_widths` dla dowolnej liczby kolumn. Weryfikacja: testy szerokości dla 58, 14, 6 i 1 kolumny oraz tabeli spotów; testy tekstu komórek scenariuszy „QTH stacji i korespondenta”, „Nadpisane QTH stacji” i „Potwierdzenie i wysłanie LoTW”; testy listy kolumn scenariuszy „Domyślne kolumny Last QSO”, „Kolejność po dodaniu kolumny”, „Last QSO w zawodach” i „Wymiana w trybie Standard”.
- [x] 3.2 Dodać etykiety kolumn i grup w pl i en, z jednoznacznymi nazwami pól stacji. Weryfikacja: test, że w obu językach żadne dwie kolumny nie mają tej samej etykiety w menu ani w nagłówku; testy zgodności kluczy przechodzą.
- [x] 3.3 Rysować nagłówek Last QSO zawsze, z podpowiedzią pod nim przy pustym znaku. Weryfikacja: testy scenariuszy „Nagłówek przy pustym znaku” i „Nagłówek bez wcześniejszych łączności”.
- [x] 3.4 Przywracać domyślne sortowanie po ukryciu kolumny sortowania, także zapamiętanego na czas trybu Contest. Weryfikacja: testy `App` trzech scenariuszy wymagania „Sortowanie po ukryciu kolumny” i scenariusza „Zmiana kolumn w zawodach”.

## 4. Menu kontekstowe (D4, D6)

- [x] 4.1 Dodać widżet prawego przycisku na nagłówku i menu z grupami, polami wyboru i „Przywróć domyślne”, na poziomie okna systemowego. Weryfikacja: testy: prawy przycisk na nagłówku otwiera menu, na wierszu nie, a lewy na nagłówku nadal sortuje; położenie menu przy krawędziach i w niskim oknie; testy `App` scenariuszy „Zmiana tylko w Last QSO”, „Nagłówek w Last QSO bez znaku”, „Ostatnia wybrana kolumna” i „Przywrócenie w Last QSO”.
- [x] 4.2 Zamykać menu klawiszem Esc, kliknięciem poza nim, z zamknięciem okna i logu oraz przy zmianie trybu okien. Weryfikacja: testy `App` w obu trybach okien: scenariusz „Zamknięcie menu klawiszem Esc”, Esc w innym oknie systemowym nie zamyka menu, Esc przy nadawaniu CW najpierw zamyka menu.
- [x] 4.3 Dopisać w podpowiedzi nagłówka Log informację o prawym przycisku, a w README, w części „Ustawienia”, wybór kolumn, wartości domyślne i zachowanie w trybie Contest. Weryfikacja: opis zgodny ze specyfikacją i nazwami w interfejsie.

## 5. Sprawdzenie całości

- [x] 5.1 Zmierzyć na logu ze 100 000 QSO z `generate.rs` czas sortowania i wyszukiwania, czas wczytania oraz zużycie pamięci. Weryfikacja: sortowanie według dodanej kolumny i wyszukiwanie poniżej 0,5 s; czas wczytania i pamięć podane w podsumowaniu.
- [x] 5.2 Sprawdzić ręcznie w uruchomionym programie, w obu trybach okien: menu z niskiej ramki Last QSO (przewijanie do „Przywróć domyślne”), tabela ze wszystkimi kolumnami, jasny i ciemny motyw, zachowanie wyboru po ponownym uruchomieniu. Weryfikacja: wszystkie punkty działają zgodnie ze specyfikacją.
- [x] 5.3 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-qso-table-columns --strict`. Weryfikacja: wszystkie trzy przechodzą.
