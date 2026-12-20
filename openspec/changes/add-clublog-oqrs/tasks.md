# Tasks

## 1. Karta zamówiona

- [ ] 1.1 Dodać `Confirmation::requested` dla karty QSL z odczytem i zapisem `qsl_rcvd = 'R'`; zapis karty otrzymanej czyści „zamówiona”, a DXCC i dyplomy liczą tylko kartę otrzymaną (design D1). Opisać `R` w `docs/schema.md`. Weryfikacja: testy `oxilog-core` zapisu i odczytu trzech stanów karty oraz scenariusza „Zamówiona karta nie potwierdza”.
- [ ] 1.2 Import i eksport `QSL_RCVD` R (design D1). Weryfikacja: test scenariusza „Import i eksport zamówionej karty” oraz test, że `LOTW_QSL_RCVD` R zostaje polem dodatkowym.
- [ ] 1.3 Wybór stanu karty „nieotrzymana / zamówiona / otrzymana” w Edycji QSO, z datą tylko przy „otrzymana”, z tekstami w `pl.ftl` i `en.ftl`. Weryfikacja: test scenariusza „Zamówiona karta otrzymana” i test kompletności tłumaczeń.

## 2. Dopasowanie zamówień

- [ ] 2.1 Dodać `QslSource::ClubLogOqrs`: wiersze z efektywnym znakiem stacji, dopasowanie tylko w obrębie `STATION_CALLSIGN`, „już potwierdzone” dla karty otrzymanej albo zamówionej i zapis `R` bez zmiany daty (design D4). Weryfikacja: testy `oxilog-core` scenariuszy „Zamówiona karta od ekspedycji” i „Karta już otrzymana”, test QSO innego znaku stacji (bez zmiany) i test, że data ostatniego pobrania zapisuje się razem z oznaczeniem.

## 3. Pobieranie z Club Log

- [ ] 3.1 Pobieranie stron `oqrs-matches` dla jednego znaku: `since`, `limit`, `cursor`, ukośnik w ścieżce, odczyt wierszy, pomijanie wierszy z innym `dxcall`, 403 jako znak spoza konta, 401, 429 i inne błędy (design D2). Weryfikacja: testy na atrapie transportu z próbkami `oqrs-page1.json`, `oqrs-page2.json` i `oqrs-empty.json` oraz test zbudowanego zapytania (adres z parametrami, token tylko w nagłówku `Authorization`).
- [ ] 3.2 Zamiana wierszy wszystkich znaków na ADIF z pasmem w metrach (design D3). Weryfikacja: test rekordu z próbki i test odwzorowania każdego pasma Club Log.
- [ ] 3.3 Podłączyć `ConfirmationSource` Club Log do przebiegu pobierania, z etykietą „Pobierz zamówienia OQRS z Club Log”, znakami stacji z logu i `since` z daty ostatniego pobrania (design D2, D5). Weryfikacja: testy scenariuszy „Pierwsze pobranie”, „Znak spoza konta” i „Limit zapytań w trakcie” na atrapie transportu.
- [ ] 3.4 Raport z pobrania zamówień (design D5). Weryfikacja: test scenariusza „Zamówienie bez QSO” i test listy znaków spoza konta w raporcie.

## 4. Dziennik i dokumentacja

- [ ] 4.1 Dodać wpisy z wymagania „Wpisy pobierania OQRS w Dzienniku”, po angielsku (design D6). Weryfikacja: test scenariusza „Strony w Dzienniku” i test, że żaden wpis nie zawiera tokenu.
- [ ] 4.2 Opisać pobieranie zamówień OQRS i stan karty „zamówiona” w `docs/club-log.md`. Weryfikacja: dokument zgodny ze spec `club-log-oqrs` i `qsl-confirmations`.

## 5. Sprawdzenie całości

- [ ] 5.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-clublog-oqrs --strict`. Weryfikacja: wszystko przechodzi.
- [ ] 5.2 Ręcznie, na prawdziwym koncie Club Log z zamówieniami OQRS: pobrać zamówienia, sprawdzić karty „zamówiona” w Edycji QSO i eksport ADIF, pobrać ponownie bez zmian, oznaczyć jedną kartę jako otrzymaną. Weryfikacja: operator potwierdza wyniki w raporcie, w Dzienniku (`--debug`) i w logu.
