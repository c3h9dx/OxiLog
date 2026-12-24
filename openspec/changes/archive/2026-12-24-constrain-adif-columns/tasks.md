# Zadania

## 1. Walidacja w rdzeniu

- [x] 1.1 Sprawdzać w `validate_qso` listę pasm i zgodność pasma z częstotliwością, z osobnym komunikatem dla pasma nadawania w `pl.ftl` i `en.ftl` (D5). Weryfikacja: testy pięciu scenariuszy wymagania „Poprawność pasma”, w tym New QSO i Edycja QSO na formularzach.
- [x] 1.2 Przyjmować `stx` i `srx` od 0 w `validate_qso` i `to_qso`, z komunikatem o liczbie nieujemnej (D5). Weryfikacja: testy scenariuszy „Numer zero”, „Numer ujemny” i „Zero z pliku” oraz test, że po QSO z `STX` 0 następny numer w zawodach to 1.
- [x] 1.3 Sprawdzać zakresy `my_dxcc`, `my_cq_zone` i `my_itu_zone` w `StationValues::set` (D5). Weryfikacja: testy obu scenariuszy wymagania „Zakresy DXCC i stref w Profilu QSO” oraz scenariusza „Strefa spoza zakresu” z importu Auto.

## 2. Pasmo w imporcie ADIF

- [x] 2.1 Dodać w `band.rs` funkcję ustalającą pasmo z tekstu i częstotliwości i użyć jej w `to_qso` dla `BAND`/`FREQ` oraz `BAND_RX`/`FREQ_RX` (D2). Weryfikacja: test tabelaryczny funkcji oraz testy scenariuszy wymagań „Nieznane pasmo”, „Pasmo bez jednostki” i „Pasmo sprzeczne z częstotliwością”; istniejący test `BAND_RX` 70CM z `FREQ_RX` 145.950 przechodzi bez zmian.
- [x] 2.2 Dodać przyczyny odrzucenia „nieznane pasmo” i „pasmo niezgodne z częstotliwością” w problematycznych wpisach oraz w błędzie zapisu z WSJT-X, w `pl.ftl` i `en.ftl` (D2). Weryfikacja: test tekstu problematycznych wpisów z obiema przyczynami.
- [x] 2.3 Dodać wpisy INFO i WARN o pasmach po imporcie. Weryfikacja: testy obu scenariuszy wymagania „Wpisy o pasmach z importu ADIF” z dokładną treścią.
- [x] 2.4 Opisać w `README.md` poprawianie i odrzucanie pasm w imporcie oraz sprawdzanie pasma w New QSO i Edycji QSO. Weryfikacja: opis zgadza się z komunikatami programu.

## 3. Stany potwierdzeń i wysłania

- [x] 3.1 Zamienić `Confirmation::rcvd` na typ z czterema stanami, z odczytem i zapisem litery, i użyć metody „czy otrzymane” w dyplomach, VUCC, liście i naklejkach (D3). Weryfikacja: testy scenariuszy „Zamówiona karta w dyplomach” i „Potwierdzenie z LoTW”.
- [x] 3.2 Zachować R i I w Edycji QSO, dopóki użytkownik nie zmieni potwierdzenia (D3). Weryfikacja: testy scenariuszy „Edycja innego pola” i „Cofnięcie potwierdzenia” na formularzu.
- [x] 3.3 Importować i eksportować wszystkie stany odbioru, V jako Y, a w rekordzie dla Club Log zostawić tylko Y (D3). Weryfikacja: testy czterech scenariuszy wymagania „Stany potwierdzeń w ADIF” oraz test, że rekord dla Club Log z QSO w stanie R nie ma `QSL_RCVD`.
- [x] 3.4 Zapisywać „do wysłania” dla LoTW i eQSL jako N i odczytywać N jako brak litery (D4). Weryfikacja: testy scenariuszy „Domyślne stany serwisów” i „Zachowanie wartości z pliku” oraz test, że QSO z N w bazie trafia do wysyłki LoTW i eQSL.
- [x] 3.5 Przesyłać w API synchronizacji literę stanu odbioru i zaktualizować `docs/sync-api.json` (D3). Weryfikacja: testy obu scenariuszy wymagania „Stany potwierdzeń w nowych QSO ze slave”; testy zgodności API z opisem przechodzą.

## 4. Schemat bazy

- [x] 4.1 Dodać `CHECK`, wartości domyślne i `STRICT` w `0001_init.sql`, bez zmiany wersji schematu i widoku (D1). Weryfikacja: test schematu dla każdej kolumny z tabeli w D1: wartości z list w Ruście i granice zakresów przyjęte, wartości spoza nich odrzucone, NULL zgodnie z tabelą; testy scenariuszy z `log-storage`; istniejące testy schematu przechodzą.
- [x] 4.2 Opisać listy, zakresy i znaczenie NULL w `docs/schema.md`, także w części o regułach, których baza nie wymusza. Zaktualizować wiersze tych kolumn w `docs/review-schematu-adif.md` i `docs/review-adif-3.1.8.csv`. Weryfikacja: opis każdej kolumny z D1 zgadza się z `0001_init.sql`.

## 5. Sprawdzenie całości

- [x] 5.1 Zaimportować prawdziwy plik ADIF do nowego logu i wyeksportować go. Weryfikacja: import kończy się bez błędu bazy, a każdy rekord odrzucony z powodu pasma ma w problematycznych wpisach właściwą przyczynę.
- [x] 5.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate constrain-adif-columns --strict`. Weryfikacja: wszystkie trzy przechodzą.
