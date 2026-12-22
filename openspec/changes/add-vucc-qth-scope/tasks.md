# Tasks

## 1. Zakres QTH

- [ ] 1.1 Zaimplementować listę własnych pozycji, wybór i poświadczenie dwóch limitów w stanie widoku (design D1). Weryfikacja: testy wyniku wstępnego przed poświadczeniem, dwóch QTH przeglądanych osobno, nadpisania QTH w QSO, pozycji z samym `MY_VUCC_GRIDS` i bez lokatora oraz utraty poświadczenia po zmianie wyboru i po zmianie lokatora profilu.
- [ ] 1.2 Pokazać wybór pozycji i poświadczenie w szczegółach VUCC, bez oznaczenia „wstępny” dla poświadczonych kategorii. Weryfikacja: test aplikacji rysujący widok z wyborem i bez niego, w tym 2M poświadczone przy niepoświadczonym 3CM.

## 2. Dokumentacja i sprawdzenie

- [ ] 2.1 Uzupełnić README i `docs/awards.md` o zakres QTH oraz usunąć zakres QTH z sekcji „Czego OxiLog jeszcze nie liczy”. Weryfikacja: każda reguła ma odpowiednik w testach z grupy 1.
- [ ] 2.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-vucc-qth-scope --strict`. Weryfikacja: wszystkie trzy przechodzą.
- [ ] 2.3 Ręcznie, na kopii logu: wybrać QTH i poświadczyć zakres. Weryfikacja: operator potwierdza zmianę wyniku i zniknięcie oznaczenia „wstępny”.

## Workflow follow-up

- Wdrożyć i zarchiwizować po `add-qso-propagation-entry`.
