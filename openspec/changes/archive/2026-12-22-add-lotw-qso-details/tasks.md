# Tasks

Wdrażać po zmianie `remove-qso-country`.

## 1. Kolumna `cnty`

- [x] 1.1 Dodać `cnty TEXT` do `qso` w `crates/core/migrations/sqlite/0006_contest.sql` (obok `state`) i do widoku `qso_effective` w `0008_adif_extra.sql` (design D4); pole `cnty` w modelu `Qso`, odczyt i zapis w `store.rs`, lista kolumn w `schema_tests.rs`. Weryfikacja: `cargo test -p oxilog-core` przechodzi, w tym test schematu z nową kolumną i test zapisu i odczytu QSO z hrabstwem.
- [x] 1.2 Import i eksport ADIF `CNTY` z kolumny (`adif/map.rs`), bez trafiania do `adif_extra` (wymaganie „Hrabstwo korespondenta w ADIF”). Weryfikacja: testy scenariuszy „Import hrabstwa” i „Eksport hrabstwa”.
- [x] 1.3 Pole „Hrabstwo” w Edycji QSO obok pola regionu (`EditField::Cnty`, `ui.rs`, `app.rs`, etykiety w `pl.ftl` i `en.ftl`), z obcięciem spacji i pustą wartością jako brakiem (wymaganie „Hrabstwo korespondenta”). Weryfikacja: testy scenariuszy „Wpisanie hrabstwa” i „Wyczyszczenie hrabstwa” na stanie edycji.

## 2. Dane korespondenta w imporcie potwierdzeń

- [x] 2.1 `qsl::plan` dla rekordów LoTW z `QSL_RCVD` Y odczytuje i sprawdza `DXCC`, `CQZ`, `ITUZ`, `GRIDSQUARE`, `STATE`, `CNTY`, `IOTA` (design D1), także dla QSO już potwierdzonego; `MatchRow` dostaje bieżące wartości tych pól, a `plan` zwraca listę zmian według D2 (nadpisanie DXCC i stref, kontynent nowego DXCC z listy krajów, pozostałe tylko do pustych pól). Weryfikacja: testy `plan` bez bazy dla scenariuszy „DXCC z LoTW zastępuje wyliczone ze znaku”, „Lokator w QSO zostaje”, „Hrabstwo i IOTA”, „Niepoprawna strefa”, „Kraj skreślony”, test kontynentu dla DXCC 24 (Bouvet, prefiks `3Y/b`) oraz test, że import eQSL nie daje zmian.
- [x] 2.2 Zapis zmian w tej samej transakcji co potwierdzenia (`set_confirmations`), bez zmiany stanów wysłania; `CtyList` przekazywana do `import_confirmations` i `import_downloaded_confirmations` oraz w żądaniach z programu (design D2). Weryfikacja: test na bazie w `crates/core/tests/dxcc.rs` dla scenariusza „Dane z LoTW w raporcie” (stan Club Log „wysłane” bez zmian) i test, że ponowny import tego samego pliku nie zmienia QSO.
- [x] 2.3 `ImportReport` z liczbą QSO ze zmienionymi danymi i listą nadpisań (design D3); wiersz raportu w oknie (`qsl_report_lines`, `pl.ftl`, `en.ftl`) tylko dla LoTW. Weryfikacja: test raportu dla scenariusza „Dane z LoTW w raporcie” i test, że raport eQSL nie ma tego wiersza.

## 3. Dziennik

- [x] 3.1 Wpis WARN tylko do Dziennika, po angielsku, dla każdego nadpisania DXCC, CQZ i ITUZ przy pobraniu z LoTW i przy imporcie pliku LoTW (wymaganie „Wpis o zmianie danych z LoTW”, design D3). Weryfikacja: testy wpisów dla scenariuszy „Zmiana DXCC” (treść `LoTW: J61SY 2026-11-10 22:15 UTC: DXCC 96 -> 97`) i „Ta sama wartość” (brak wpisu) oraz test, że wpisanie do pustego pola nie daje WARN.

## 4. Dokumentacja i sprawdzenie

- [x] 4.1 Uzupełnić `docs/lotw.md`: kolumna „OxiLog” w tabeli pól rekordu (które pola zapisuje i na jakich zasadach), opis nadpisywania DXCC i stref z wpisem WARN, uzupełniania lokatora, stanu, hrabstwa i IOTA, kontynentu po zmianie DXCC, pomijania `COUNTRY` oraz informacja, że dane dostają tylko QSO z potwierdzeniami pobranymi albo zaimportowanymi po wdrożeniu. Weryfikacja: opis w `docs/lotw.md` zgodny ze spec zmiany.
- [x] 4.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-lotw-qso-details --strict`. Weryfikacja: wszystkie trzy przechodzą.
- [x] 4.3 Ręcznie, na kopii logu: zaimportować plik potwierdzeń pobrany ze strony LoTW z danymi korespondenta (opcja „Include QSL station details”) dla kilku QSO, w tym jednego z ręcznie zmienioną strefą CQ (pobranie przyrostowe zwraca tylko nowe potwierdzenia, więc starsze QSO sprawdza się plikiem). Weryfikacja: operator widzi w raporcie liczbę QSO ze zmienionymi danymi, w Dzienniku wpis WARN o strefie, a w Edycji QSO uzupełnione pola.
