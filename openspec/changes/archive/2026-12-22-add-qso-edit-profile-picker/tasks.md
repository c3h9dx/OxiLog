# Tasks

## 1. Zapis w rdzeniu

- [x] 1.1 Dodać `profile_id` do `QsoEdit` i zapis według D1 i D2 w `logbook.rs` i `store.rs`. Weryfikacja: testy rdzenia scenariuszy „Przeniesienie QSO do innego profilu”, „QSO bez profilu”, „Błąd w polu łączności”, „Wyjątek z importu” i „Nadpisana moc” oraz test nieistniejącego i zablokowanego profilu.
- [x] 1.2 Uwzględnić zmianę znaku stacji w stanie Club Log (D4). Weryfikacja: testy obu scenariuszy z `club-log`, ręcznie ustawionego stanu i niezmienionych stanów LoTW i eQSL.

## 2. Edycja QSO

- [x] 2.1 Dodać listę profili i dane stacji z wybranego profilu (D3). Weryfikacja: testy na `App`: „Podgląd przed zapisem”, powrót do pierwotnego profilu z jego wyjątkiem, przypisanie QSO bez profilu i wpis INFO Club Log.
- [x] 2.2 Sprawdzić przeliczenie zawodów po przeniesieniu. Weryfikacja: test na `App` scenariusza „QSO z aktywnych zawodów”.
- [x] 2.3 Opisać listę i jej skutki w README. Weryfikacja: opis zgodny ze specyfikacją.

## 3. Sprawdzenie całości

- [x] 3.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-qso-edit-profile-picker --strict` bez błędów.
- [x] 3.2 Ręcznie w programie, na osobnym logu po imporcie Auto z zawodami: wybór profilu w Edycji QSO, podgląd danych stacji i zapis. Weryfikacja: zrzut ekranu i wynik w podsumowaniu.
