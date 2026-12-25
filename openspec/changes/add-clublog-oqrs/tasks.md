# Tasks

## 1. Stan karty w programie

- [x] 1.1 Zamienić w Edycji QSO pole „otrzymane” karty QSL na listę stanów, z datą tylko przy „otrzymana” i tekstami w `pl.ftl` i `en.ftl` (design D5). Weryfikacja: testy scenariuszy „Karta zamówiona ręcznie”, „Zamówiona karta przyszła”, „Edycja innego pola” i „Cofnięcie potwierdzenia” oraz test, że I pokazuje się jako „pomijana”.
- [x] 1.2 Pokazać „zamówiona” w kolumnie „Karta QSL” i ustalić jej miejsce w sortowaniu (design D5). Weryfikacja: test scenariusza „Zamówiona karta” i test sortowania.
- [x] 1.3 Poprawić w `docs/qsl.md` opis pola „Karta QSL” i stanu zamówionego. Weryfikacja: dokument zgodny ze spec `qsl-confirmations` i `log-view`.

## 2. Próba: ktoś zamawia u operatora kartę direct

Decyzja operatora z 2026-12-25: próba odbywa się na końcu, po grupach 3 i 4. Jeśli dane okażą się niejednoznaczne, zasady pobierania i kod trzeba poprawić przed zakończeniem zmiany.

- [ ] 2.1 Ręcznie, na prawdziwym koncie Club Log (design D1): zapisać odpowiedź `oqrs-matches` dla znaku operatora, włączyć przyjmowanie próśb direct, poprosić inną stację z QSO w Club Log o zamówienie karty direct, sprawdzić prośbę w zakładce Inbound i pobrać odpowiedź ponownie. Zapytania mają `User-Agent` ze znakiem operatora, a token nie trafia do plików ani rozmowy. Weryfikacja: są obie odpowiedzi i ich różnica; próbka drugiej, ze zmienionymi znakami, jest w `crates/app/tests/data/clublog/`, a jej opis w `README.md`.
- [ ] 2.2 Ocenić według tabeli D1, czy prośbę da się odróżnić od własnego zamówienia i co zrobiłby z nią program, a wynik wpisać do sekcji „Kierunek zamówień”. Jeśli dane są niejednoznaczne, ustalić zasady z operatorem, a potem poprawić spec i kod z grup 3 i 4. Weryfikacja: design podaje wynik próby i decyzję operatora, a `openspec validate add-clublog-oqrs --strict` przechodzi.

## 3. Dopasowanie i zapis (oxilog-core)

- [x] 3.1 Dodać dopasowanie zamówień w obrębie efektywnego znaku stacji, z funkcją wspólną z importem potwierdzeń (design D4). Weryfikacja: testy scenariuszy „Zamówione jedno z dwóch QSO” i „Zamówienie bez QSO”, test QSO innego znaku stacji i test powtórzonego wiersza; istniejące testy `qsl` przechodzą bez zmian.
- [x] 3.2 Dodać zapis `qsl_rcvd` R w jednej transakcji dla SQLite i PostgreSQL oraz żądanie w `Service` (design D4). Weryfikacja: testy scenariuszy „Zamówiona karta od ekspedycji” i „Karta już otrzymana” oraz test, że karta pomijana i pozostałe kolumny QSL się nie zmieniają.

## 4. Pobieranie z Club Log (crates/app)

- [x] 4.1 Pobierać strony `oqrs-matches` dla jednego znaku (design D2). Weryfikacja: testy na atrapie transportu z próbkami `oqrs-*.json`, ukośnika w ścieżce, kodów 401, 403 i 429, scenariusza „Wiersz dla innego znaku” oraz braku `since` i tokenu w adresie.
- [x] 4.2 Zamieniać wiersze na ADIF (design D3). Weryfikacja: test rekordu z próbki i test pasm w metrach i centymetrach.
- [x] 4.3 Dodać polecenie w menu Synchronizacja w oknie i na macOS, przebieg dla wszystkich znaków stacji i teksty w `pl.ftl` i `en.ftl`. Weryfikacja: testy scenariuszy „Club Log w menu Synchronizacja”, „Brak otwartego logu”, „QSO dodane po poprzednim pobraniu”, „Znak spoza konta” i „Limit zapytań w trakcie”.
- [x] 4.4 Dodać raport, problematyczne wpisy, odświeżenie listy QSO i wpisy w Dzienniku (design D6). Weryfikacja: test liczb w raporcie oraz scenariuszy „Strony w Dzienniku” i „Wiersz innego znaku w Dzienniku”.
- [x] 4.5 Opisać pobieranie w `docs/club-log.md` i `docs/qsl.md`, także to, że API nie zwraca wszystkich zamówień. Weryfikacja: dokumenty zgodne ze spec `club-log-oqrs`.

## 5. Sprawdzenie całości

- [x] 5.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-clublog-oqrs --strict`. Weryfikacja: wszystko przechodzi.
- [ ] 5.2 Ręcznie, na kopii prawdziwego logu i z `User-Agent` zawierającym znak operatora: pobrać zamówienia dwa razy i porównać z zakładką Outbound. Weryfikacja: operator potwierdza oznaczone QSO, brak zmian przy drugim pobraniu i wpisy w Dzienniku (`--debug`).
