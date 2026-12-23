# Tasks

Wymaga wdrożonego `improve-contest-entry-mode`.

## 1. Błąd pola (D1, D2)

- [x] 1.1 W `crates/core/src/contest.rs` wydzielić z `allows` metody `allows_band` i `allows_opponent`. Weryfikacja: istniejące testy `allows` przechodzą bez zmian; nowy test sprawdza obie metody osobno, w tym nieznany kraj i zawody bez listy pasm.
- [x] 1.2 Dodać typ pola Contest i funkcję błędu pola w `contest_app.rs`. Weryfikacja: test każdego wiersza tabeli z D2 oraz test zgodności: formularz bez błędu zapisuje QSO, a każdy błąd z tabeli zatrzymuje zapis.
- [x] 1.3 Dodać do `Entry` zbiór pól sprawdzonych i pole ostatnio zmienione, z czyszczeniem w `clear_contact` oraz przy zmianie i zakończeniu zawodów. Weryfikacja: testy „Następna łączność”, „Przejście do układu Standard”, Esc, wybór spotu i zmiana zawodów.

## 2. Kiedy pole jest sprawdzane (D3, D4)

- [x] 2.1 Oznaczanie wszystkich pól przy próbie zapisu i usuwanie oznaczenia przy zmianie treści. Weryfikacja: testy „Kilka błędów naraz”, „Niewłaściwy kraj”, „Pusty znak i przycisk Zapisz”, „Pusta częstotliwość”, „Zawody jeszcze się wczytują”, „Poprawianie grupy”, „Wybór dozwolonej emisji” i „Przestrojenie radia”; komunikat na pasku stanu i wpis ERROR jak w istniejącym teście błędnego składnika.
- [x] 2.2 Wyjście z pola: zmiana innego pola, spacja, Tab, Enter i mysz, z identyfikatorem częstotliwości oraz subskrypcją naciśnięć myszy przy aktywnych zawodach. Weryfikacja: testy na `App` z podanym wynikiem odczytu fokusu: „Wyjście Tabem”, „Kliknięcie w inne miejsce”, „Wpis w trakcie pisania”, „Puste pole”, otwarcie listy emisji z błędną grupą, kliknięcie we własne pole i kliknięcie w innym oknie (bez oznaczenia); istniejące testy Tab i spacji przechodzą.
- [x] 2.3 Enter przy niepełnej wymianie. Weryfikacja: testy „Zaczęta grupa”, „Skasowany RST odebrany” i „Wymiana jeszcze nieodebrana”, każdy ze sprawdzeniem wysłanych komunikatów CW.

## 3. Ramka (D5)

- [x] 3.1 Dodać `style::field_error` i `style::pick_error` i użyć ich w sześciu polach tekstowych i liście emisji układu Contest. Weryfikacja: test stylu w jasnym i ciemnym wyglądzie sprawdza kolor i grubość ramki w stanach zwykłym, wskazanym myszą i z fokusem, a dla listy także otwartym; układ Standard używa nadal `style::field`.
- [x] 3.2 README, „Układ Contest w New QSO”: co oznacza czerwona ramka, kiedy się pojawia i kiedy znika. Weryfikacja: opis zgodny ze specyfikacją.

## 4. Sprawdzenie całości

- [x] 4.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate highlight-contest-entry-errors --strict` bez błędów.
- [x] 4.2 Ręcznie w programie na kopii danych, w aktywnych zawodach, w jasnym i ciemnym wyglądzie oraz w trybie jednookienkowym i wielookienkowym: wyjście z błędnej grupy Tabem i myszą, próba zapisu z kilkoma błędami, poprawienie pola i zapis. Weryfikacja: ramki pojawiają się i znikają zgodnie ze specyfikacją, a pola nie zmieniają położenia.
