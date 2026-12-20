# Tasks

## 1. Rdzeń

- [ ] 1.1 Dodać pola kwalifikacji VUCC do `QsoEdit` i zapis do `adif_extra` z zachowaniem innych pól i walidacją listy granicznej. Weryfikacja: testy zapisu propagacji SAT, usuwania pustych pól, zachowania innych tagów, odrzucenia listy JO90,JO92 i eksportu ADIF z `PROP_MODE`.
- [ ] 1.2 Zapisywać i usuwać lokatory z karty oraz ustawiać `needs_review` w transakcji edycji QSO. Zerować `needs_review` przy imporcie LoTW i przy zapisie karty. Weryfikacja: testy zapisu karty z lokatorem innym niż w logu, wycofania karty, zmiany pasma po imporcie LoTW i ponownego importu LoTW.

## 2. Edycja QSO

- [ ] 2.1 Dodać w Edycji QSO pola danych kwalifikacji VUCC i pole lokatora z karty, aktywne przy zaznaczonej karcie, z tekstami pl/en. Weryfikacja: test aplikacji z zapisem karty i propagacji, z komunikatem błędu dla listy niesąsiadującej.

## 3. Zakres QTH

- [ ] 3.1 Zaimplementować listę własnych pozycji, wybór jednej albo kilku i poświadczenie dwóch limitów w stanie widoku. Weryfikacja: testy stanu wstępnego przed poświadczeniem, dwóch QTH oddalonych o 250 km przeglądanych osobno, nadpisania QTH w QSO oraz resetu poświadczenia przy zmianie wyboru i zmianie lokatora profilu.
- [ ] 3.2 Pokazać wybór pozycji i poświadczenie w szczegółach VUCC oraz usunąć oznaczenie wyniku wstępnego dla poświadczonych kategorii. Weryfikacja: test aplikacji rysujący widok z wyborem i bez niego.

## 4. Dokumentacja i sprawdzenie

- [ ] 4.1 Uzupełnić README i `docs/awards.md` o lokatory z karty, dane kwalifikacji w Edycji QSO, ponowną weryfikację i zakres QTH. Usunąć te punkty z sekcji „Czego HLog jeszcze nie liczy”. Weryfikacja: każda reguła w dokumencie ma odpowiednik w testach z zadań 1–3.
- [ ] 4.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` oraz `openspec validate add-vucc-card-qth-scope --strict`, a potem sprawdzić ręcznie na kopii logu zapis karty, zmianę pasma i poświadczenie zakresu. Weryfikacja: testy przechodzą, a operator potwierdza ręczne sprawdzenie.

## Workflow follow-up

- Wdrożyć i zarchiwizować po `add-vucc-award`.
