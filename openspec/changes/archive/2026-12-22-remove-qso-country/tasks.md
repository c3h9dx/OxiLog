# Tasks

## 1. Rdzeń

- [x] 1.1 Dodać `CtyList::name(dxcc)` (design D2). Weryfikacja: test zwraca nazwę dla 230 i dla 24 (Bouvet, prefiks `3Y/b`), a `None` dla 81.
- [x] 1.2 Usunąć kolumnę `country` z `0004_dxcc_qsl.sql` i z widoku `qso_effective` w plikach `0004`–`0008` oraz pole z `DxccFields`, `store.rs` i `logbook.rs` (design D1). Weryfikacja: `schema_tests.rs` bez `country` na liście kolumn, `migrate.rs` i `crates/core/tests/dxcc.rs` przechodzą.
- [x] 1.3 Pomijać `COUNTRY` w imporcie, także powtórzone, i nie zapisywać go w eksporcie (`adif/map.rs`, design D4). Weryfikacja: testy scenariuszy „Import i eksport rekordu z COUNTRY”, „Rekord tylko z COUNTRY” i „Kraj skreślony w eksporcie”, test rekordu z dwoma polami `COUNTRY` i pustymi polami dodatkowymi oraz test zapisu rekordu WSJT-X z `COUNTRY`.

## 2. Edycja QSO

- [x] 2.1 Usunąć pole „Nazwa kraju” (`EditField::Country`, `DxccForm::country`, `field-country` w `pl.ftl` i `en.ftl`, wpis w teście `i18n.rs`) i pokazać przy numerze DXCC nazwę z listy krajów albo informację o numerze spoza listy (design D3). Weryfikacja: testy funkcji tekstu dla każdego wiersza tabeli z D3 i test scenariusza „Kraj skreślony” (zapis zachowuje DXCC 81).

## 3. Dokumentacja i sprawdzenie

- [x] 3.1 Zaktualizować `docs/schema.md` (historia wersji i tabela kolumn), `docs/review-schematu-adif.md` i wiersz `COUNTRY` w `docs/review-adif-3.1.8.csv`: brak kolumny, pole pomijane w imporcie i eksporcie. Oba pliki `review-*` mają niewkomitowane zmiany użytkownika, więc zmienić tylko te wiersze. Weryfikacja: `grep -nw country crates/core/migrations/sqlite/*.sql crates/core/src/store.rs crates/core/src/model.rs docs/schema.md` nic nie znajduje.
- [x] 3.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate remove-qso-country --strict`. Weryfikacja: wszystkie trzy przechodzą.
- [x] 3.3 Ręcznie, na nowym logu: otworzyć Edycję QSO, zmienić numer DXCC na inny kraj i na 81, zapisać i wyeksportować log. Weryfikacja: operator widzi nazwę zmieniającą się z numerem i informację przy 81, a plik ADIF ma `DXCC` bez `COUNTRY`.
