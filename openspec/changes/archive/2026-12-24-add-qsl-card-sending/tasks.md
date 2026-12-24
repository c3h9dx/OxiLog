# Zadania

## 1. Baza i rdzeń

- [x] 1.1 Dodać kolumny i ograniczenia w `0001_init.sql` i `0004_dxcc_qsl.sql` oraz kolumny w widoku `qso_effective` (D1); zapisywać `N` zamiast `NULL` w `qsl_rcvd`; opisać kolumny w `docs/schema.md` i `docs/review-schematu-adif.md`. Weryfikacja: testy schematu: domyślne `N` w obu kolumnach, odrzucone `NULL`, małe litery i litery spoza listy; istniejące testy potwierdzeń, DXCC i dyplomów przechodzą.
- [x] 1.2 Dodać model `CardSent` z odczytem i zapisem w QSO (D2, D3). Weryfikacja: testy `oxilog-core` zapisu i odczytu każdego stanu, drogi i managera oraz scenariuszy „Nowe QSO” i „Wysłana karta nie potwierdza”.
- [x] 1.3 Dodać zmianę danych karty w edycji QSO w `logbook.rs`, z datą, kontrolą daty i usuwaniem pól dodatkowych (D3, D4). Weryfikacja: testy scenariuszy „Droga przed wysłaniem”, „Karta do druku”, „Karta wysłana bez daty”, „Cofnięcie wysłania”, „Edycja innego pola” i „Karta wysłana po wysyłce do Club Log” oraz odrzucenia niepoprawnej daty.

## 2. ADIF

- [x] 2.1 Dodać import i eksport czterech pól oraz przyjmowanie `QSL_RCVD` N w `adif/map.rs` (D3, D4). W testach, które używają `QSL_VIA` albo `QSL_SENT` jako przykładu pola dodatkowego, wziąć inne nieobsługiwane pole. Weryfikacja: testy wszystkich scenariuszy z `specs/adif-exchange`; `QSL_RCVD` R, I i V zostaje polem dodatkowym; rekordy dla LoTW, eQSL i Club Log nie mają nowych pól.
- [x] 2.2 Poprawić w `README.md` akapit „Pola dodatkowe” i dopisać pola karty w opisie ADIF. Weryfikacja: opis zgodny ze specyfikacją, a przykłady pól dodatkowych nie są polami z kolumnami.

## 3. Synchronizacja

- [x] 3.1 Dodać cztery pola do `sync_api.rs` i `docs/sync-api.json`, przenosić je z nowymi QSO, odrzucać niepoprawne wartości i pomijać w porównaniu (D5). Weryfikacja: testy scenariuszy „Karta w kolejce na slave” i „Karta obsłużona na masterze”, litery spoza listy i niepoprawnej daty; istniejące testy zgodności z `docs/sync-api.json` przechodzą.

## 4. Edycja QSO

- [x] 4.1 Dodać w Edycji QSO, pod potwierdzeniami, stan karty z datą, drogę i managera, z tekstami w `pl.ftl` i `en.ftl` (D2). Weryfikacja: testy na `App` ustawienia każdego stanu, drogi i managera, błędu daty oraz zapisu bez zmian; test zgodności kluczy tłumaczeń przechodzi.
- [x] 4.2 Opisać własną kartę w `README.md`, w części „Potwierdzenia QSL”. Weryfikacja: nazwy stanów i dróg zgodne z `pl.ftl`.

## 5. Sprawdzenie całości

- [x] 5.1 Sprawdzić ręcznie na nowym logu: ustawić w Edycji QSO każdy stan, drogę i managera, wyeksportować log i zaimportować plik do drugiego nowego logu, w obu językach. Weryfikacja: dane karty w drugim logu są takie same, a pola w Edycji QSO nie są ucięte.
- [x] 5.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-qsl-card-sending --strict`. Weryfikacja: wszystkie trzy przechodzą.

## Workflow follow-up

- Wdrożyć przed `add-clublog-oqrs`, która korzysta z ograniczeń kolumny `qsl_rcvd`.
