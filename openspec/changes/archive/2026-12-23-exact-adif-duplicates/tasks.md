# Tasks

## 1. Reguła duplikatu (D1–D3)

- [x] 1.1 Dodać do `ImportedQso` znacznik sekund w `TIME_ON`. Weryfikacja: test `to_qso` dla `1830`, `183000` i `183042`.
- [x] 1.2 Porównywać dokładny czas albo minutę w `import_adif_named` i przenieść `DUPLICATE_WINDOW_SECS` do `sync.rs`. Weryfikacja: testy scenariuszy „Dwa bliskie QSO w pliku”, „Bliskie QSO w logu”, „Rekord bez sekund”, „Rekord bez sekund wcześniej w pliku” (w obu kolejnościach) i „Ponowny import tego samego pliku”; test `duplikaty_w_pliku_i_granica_pieciu_minut` zastąpiony nową regułą; testy innego pasma, innej emisji i QSO bez pasma w logu nadal przechodzą.
- [x] 1.3 Sprawdzić, że zmiana nie rusza potwierdzeń i synchronizacji. Weryfikacja: test scenariusza „Potwierdzenie z innym czasem”; istniejące testy `qsl` i `log_sync`, w tym granica 300 s, przechodzą bez zmian.
- [x] 1.4 Opisać w README, „Import i eksport ADIF”, nową regułę i osobne polecenie importu potwierdzeń. Weryfikacja: opis zgodny ze specyfikacją, bez wzmianki o 5 minutach przy imporcie ADIF.

## 2. Raport i Dziennik (D4, D5)

- [x] 2.1 Zamienić `ImportSummary.duplicates` na listę z numerem i danymi rekordu oraz pochodzeniem pasującego QSO. Weryfikacja: testy rdzenia scenariuszy „Duplikat QSO z logu” i „Duplikat w pliku”.
- [x] 2.2 Pokazać duplikaty w raporcie importu, z tłumaczeniami pl i en. Weryfikacja: testy `report_lines` dla duplikatu z logu, duplikatu z pliku i scenariusza „Duża liczba duplikatów”; test zgodności kluczy tłumaczeń przechodzi.
- [x] 2.3 Dodać `duplicates=` do podsumowania w Dzienniku i poprawić przykład wpisu w README. Weryfikacja: test `App` scenariusza „Import z duplikatami”; dotychczasowe testy treści wpisu poprawione.
- [x] 2.4 Opisać w README listę duplikatów w raporcie. Weryfikacja: opis zgodny ze specyfikacją.

## 3. Sprawdzenie całości

- [x] 3.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate exact-adif-duplicates --strict`. Weryfikacja: wszystkie trzy przechodzą.
