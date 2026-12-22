# Tasks

## 1. Własne lokatory graniczne w profilu

- [x] 1.1 Przenieść `my_vucc_grids` do pól stacji: kolumna w `qso_profile`, `COALESCE` w widoku, `STATION_FIELDS`, usunięcie z `Propagation` i osobnych ścieżek w `store.rs` oraz `adif/map.rs`, `VuccRow` z wartości efektywnej, etykiety pl/en (design D1). Weryfikacja: testy schematu, `migrate.rs` i `station_fields.rs` (14 pól chronionych) przechodzą. Nowe testy: dziedziczenie po zmianie profilu, przywrócenie danych z profilu, usunięcie profilu z zachowaniem QSO, licznik „do uzupełnienia” w VUCC dla QSO z samą listą w profilu.
- [x] 1.2 Dodać sprawdzanie listy w `values::normalize` i zgodności z lokatorem w `validate_profile`, z nowymi rodzajami błędu i tekstami pl/en (design D2). Weryfikacja: testy scenariuszy z delty `qso-profiles` i nadpisania KN09,KN29 w QSO bez profilu.
- [x] 1.3 Dostosować import i eksport ADIF oraz Auto do 14 pól, z listą sprzeczną z `MY_GRIDSQUARE` w polach dodatkowych i poprawioną podpowiedzią Auto w pl/en. Weryfikacja: testy scenariuszy z delty `adif-exchange`, w tym treści wpisu WARN; `import_profiles.rs` z 14. polem; jeden tag `MY_VUCC_GRIDS` w eksporcie; LoggedADIF z WSJT-X dziedziczy listę z profilu.
- [x] 1.4 Zaktualizować dokumentację profilu i importu: README (14 pól w Auto, New QSO i WSJT-X), `docs/schema.md`, `docs/review-schematu-adif.md` (z liczbą kolumn `qso_profile`), `docs/review-adif-3.1.8.csv` i `docs/dyplomy_krotkofalarskie.md`. Weryfikacja: liczby kolumn zgadzają się z `PRAGMA table_info`, a w README nie ma już „13 danych” ani „13 pól”.

## 2. Edycja QSO

- [x] 2.1 Dodać `band_rx`, `freq_rx` i `vucc_grids` do `QsoEdit`, zapisu w `store.rs` i `drop_fields`, a do `validate_qso` zgodność pasma odbioru i listy z lokatorem (design D2, D3). Weryfikacja: testy zapisu i wyczyszczenia każdego pola, scenariuszy z delty `qso-logging`, częstotliwości odbioru bez pasma i poza pasmami, niezmienionych innych tagów w `adif_extra` i stanu Club Log; testy importu przechodzą bez nowych odrzuceń.
- [x] 2.2 Dodać trzy pola w Edycji QSO z tekstami pl/en i sprawdzać nadpisania stacji przed wysłaniem zmian (design D2, D3). Weryfikacja: test aplikacji z zapisem i ponownym odczytem pól, z komunikatem dla JO90,JO92 i z QSO bez profilu, w którym błędna lista własna nie zapisuje żadnej zmiany; test kompletności tłumaczeń.

## 3. New QSO

- [x] 3.1 Dodać pola do `Entry` z regułami zachowania i czyszczenia oraz pasmem odbioru z częstotliwości (design D5). Weryfikacja: testy `state.rs` dla zapisu, Esc, spotu i częstotliwości odbioru w paśmie i poza pasmami.
- [x] 3.2 Dodać rozwijaną sekcję w układzie Standard z polem kodu i listą propagacji, podsumowaniem w nagłówku i tekstami pl/en oraz zapisywać wartości w `submit_qso`, puste przy aktywnych zawodach (design D4, D5). Weryfikacja: testy aplikacji dla scenariuszy z delty `qso-entry`, w tym dwóch kolejnych QSO satelitarnych, nieznanego kodu z wpisem ERROR, treści podsumowania i zapisu w Contest; widok rysuje się po polsku i angielsku, zwinięty i rozwinięty.
- [x] 3.3 Opisać w README sekcję New QSO, pola zostające po zapisie i nowe pola Edycji QSO, a w `docs/awards.md` miejsca, w których wpisuje się dane odbioru i lokatory graniczne obu stacji. Weryfikacja: każde opisane zachowanie ma test z grup 1–3.

## 4. Sprawdzenie całości

- [x] 4.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-qso-propagation-entry --strict`. Weryfikacja: wszystkie trzy przechodzą.
- [x] 4.2 Ręcznie, na nowym logu: ustawić w profilu lokatory graniczne, zapisać dwa QSO przez satelitę samą klawiaturą, wybrać spot z Clustra i zapisać QSO, poprawić dane odbioru w Edycji QSO. Weryfikacja: operator potwierdza wartości w Edycji QSO i zmianę wyniku w VUCC.

## Workflow follow-up

- Wdrożyć i zarchiwizować przed `add-vucc-qth-scope`.
