# Tasks

## 1. Zapis z podanym czasem (oxilog-core)

- [x] 1.1 Dodać opcjonalny czas do `Request::SaveQso` i zapisu w `Logbook`, z `Invalid::InFuture` i tolerancją 5 minut (design D1, D2). Weryfikacja: testy zapisu bez czasu, z czasem z przeszłości, z niepoprawnym czasem, 4 minuty naprzód (zapis) i godzinę naprzód (odmowa bez zmian w logu); istniejące testy zapisu przechodzą.

## 2. New QSO (crates/app)

- [x] 2.1 Dodać ręczny czas do `Entry`, składanie daty i czasu oraz przekazanie do zapisu, z pominięciem w układzie Contest (design D2–D4). Weryfikacja: testy scenariuszy „Zapis z czasem bieżącym”, „Zapis z ręcznym czasem”, „Kilka QSO z papieru”, „Esc”, „Powrót do czasu bieżącego”, „Ponowne otwarcie logu” i „Zawody przy ustawionym ręcznym czasie” oraz test, że spot nie zmienia ręcznego czasu.
- [x] 2.2 Dodać wiersz czasu w układzie Standard z przełącznikiem, ostrzeżeniem i czerwoną ramką oraz teksty w `pl.ftl` i `en.ftl`, także dla `Invalid::InFuture` (design D5). Weryfikacja: testy scenariuszy „Ostrzeżenie po zapisie”, „Nieistniejąca data”, „Czas z przyszłości” i „Spóźniony zegar komputera” oraz test kompletności tłumaczeń.
- [x] 2.3 Liczyć pogodę kosmiczną dla czasu zapisywanego QSO i dodać wpis INFO (design D6). Weryfikacja: testy scenariuszy „QSO sprzed kilku dni”, „Część wartości ważna”, „Zapis z ręcznym czasem w Dzienniku”, „Zapis z czasem bieżącym w Dzienniku” i „Odrzucony czas w Dzienniku”.
- [x] 2.4 Dopisać w `docs/shortcuts.md`, że Esc zostawia ręczny czas. Weryfikacja: opis zgodny ze spec `qso-entry`.

- [x] 2.5 Ustawiać SFI, K i A po zmianie czasu w Edycji QSO, w rdzeniu i obu bazach, z wpisem INFO (design D7). Weryfikacja: testy scenariuszy „Edycja innego pola”, „Ważne wartości dla nowego czasu”, „Mała poprawka starego QSO”, „Zmiana większa niż okres K”, „Zmiana większa niż doba”, „Usunięte K w Dzienniku” i „Zachowane wartości w Dzienniku”.

## 3. Sprawdzenie całości

- [x] 3.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-manual-qso-time --strict`. Weryfikacja: wszystko przechodzi.
- [x] 3.2 Ręcznie w programie: zapisać dwa QSO z ręcznym czasem i jedno po powrocie do „Czas teraz”, sprawdzić Tab, Shift+Tab i wygląd w jasnym i ciemnym motywie. Weryfikacja: operator potwierdza czasy w oknie Log i czytelność ostrzeżenia.
