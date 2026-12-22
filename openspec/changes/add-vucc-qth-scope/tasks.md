# Tasks

## 1. Dane kwalifikacji w Edycji QSO

- [ ] 1.1 Dodać pola kwalifikacji do `QsoEdit` z walidacją i zapisem do kolumn (design D1). Weryfikacja: testy zapisu każdego pola, NULL dla pustych pól, odrzucenia listy JO90,JO92, listy bez lokatora QSO i `FREQ_RX` spoza `BAND_RX`, usunięcia niepoprawnej wartości z `adif_extra` (inne tagi bez zmian) i niezmienionego stanu Club Log.
- [ ] 1.2 Dodać pola w Edycji QSO z tekstami pl/en. Weryfikacja: test aplikacji z zapisem lokatorów granicznych i pasma odbioru, z komunikatem błędu dla listy niesąsiadującej.

## 2. Zakres QTH

- [ ] 2.1 Zaimplementować listę własnych pozycji, wybór i poświadczenie dwóch limitów w stanie widoku (design D2). Weryfikacja: testy wyniku wstępnego przed poświadczeniem, dwóch QTH przeglądanych osobno, nadpisania QTH w QSO, pozycji z samym `MY_VUCC_GRIDS` i bez lokatora oraz utraty poświadczenia po zmianie wyboru i po zmianie lokatora profilu.
- [ ] 2.2 Pokazać wybór pozycji i poświadczenie w szczegółach VUCC, bez oznaczenia „wstępny” dla poświadczonych kategorii. Weryfikacja: test aplikacji rysujący widok z wyborem i bez niego, w tym 2M poświadczone przy niepoświadczonym 3CM.

## 3. Dokumentacja i sprawdzenie

- [ ] 3.1 Uzupełnić README i `docs/awards.md` o dane kwalifikacji w Edycji QSO i zakres QTH oraz usunąć zakres QTH z sekcji „Czego OxiLog jeszcze nie liczy”. Weryfikacja: każda reguła ma odpowiednik w testach z zadań 1–2.
- [ ] 3.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-vucc-qth-scope --strict`. Weryfikacja: wszystkie trzy przechodzą.
- [ ] 3.3 Ręcznie, na kopii logu: wpisać lokatory graniczne, wybrać QTH i poświadczyć zakres. Weryfikacja: operator potwierdza zmianę wyniku i zniknięcie oznaczenia „wstępny”.

## Workflow follow-up

- Wdrożyć i zarchiwizować po `add-vucc-award`.
