# Tasks

## 1. Rdzeń: wymiana, duplikaty, makra, ESM

- [x] 1.1 Migracja `0005_exchange.sql` (`stx_string`, `srx_string`, indeks `(call, band, profile_id)`), pola w `NewQso`, `QsoEdit` i rekordzie QSO, zapytanie o duplikat z grupą emisji (D5). Weryfikacja: testy: „Zapis wymiany”, „Ten sam znak na tym samym paśmie”, „Inne pasmo”, inny profil to nie duplikat; pomiar zapytania na logu 100 000 QSO (oczekiwane < 5 ms, wynik w opisie przeglądu).
- [x] 1.2 Rozwijanie makr i automat ESM jako czyste funkcje (D2, D3). Weryfikacja: testy: „Komunikat z wymianą”, nieznane makro dosłownie, `{MYCALL}` z nadpisania w New QSO; wszystkie wiersze tabeli ESM dla Run i S&P, w tym „Pełne QSO w trybie Run” i „S&P”.

## 2. Układ Contest (qso-entry)

- [x] 2.1 Wybór układu (menu i Ctrl+L / Cmd+L, `Settings.entry_layout`), wspólny stan `Entry` z polem odebranej wymiany (D1). Weryfikacja: test stanu: przełączenie zachowuje pola; ręcznie scenariusze „Przełączenie z wpisanym znakiem” i „Układ po ponownym uruchomieniu” w obu trybach okien.
- [x] 2.2 Widok Contest: linia pól, wiersz z częstotliwością, pasmem, emisją, trybem i nadawaną wymianą, domyślne RST według grupy emisji, Spacja między polami, tryb Run/S&P (Ctrl+R), oznaczenie duplikatu w obu układach; tłumaczenia pl i en. Weryfikacja: testy stanu: RST po zapisie, przejścia Spacją; ręcznie scenariusze „Raporty po zapisie”, „Przejście do wymiany”, „Zmiana trybu”, oznaczenie duplikatu przy wpisywaniu.
- [x] 2.3 Karta Komunikaty w Ustawieniach (`Settings.messages`, wartości domyślne z D3), klawisze F1–F8 i ESM w widoku Contest. Weryfikacja: test odczytu starego `settings.ron` bez pól; ręcznie scenariusz „Zmiana komunikatu CQ”.

## 3. CW przez radio (rig-control)

- [x] 3.1 Polecenia `b`, `\stop_morse` i `L KEYSPD` w kliencie `rigctld`, szacowanie czasu nadawania, Esc przerywa albo czyści, PgUp/PgDn zmienia szybkość (10–50 WPM, zapamiętana lokalnie), komunikaty o braku radia, emisji innej niż CW i braku obsługi Morse'a (D4). Weryfikacja: testy z udawanym `rigctld`: treść poleceń, odrzucenie znaków spoza alfabetu Morse'a, `RPRT` z błędem daje komunikat; ręcznie z `rigctld -m 1` scenariusze „Komunikat CW”, „Komunikat bez radia”, „Przerwanie CQ”, „Szybciej”.
- [x] 3.2 Sprawdzenie całości z radiem użytkownika (jeśli obsługuje Morse'a przez CAT) albo z `rigctld -m 1`: seria 20 QSO w trybie Run tylko klawiaturą (Enter, Spacja, F-klawisze), duplikaty, przełączanie układów. README: układ Contest, skróty, karta Komunikaty, wymagania radia do CW. Weryfikacja: wyniki w opisie przeglądu; `cargo test --workspace` i `cargo clippy --workspace --all-targets -- -D warnings` bez błędów.

## Stan weryfikacji

- Zapytanie o duplikat na kopii logu ze 100 007 QSO używa indeksu `qso_call_band_profile`. Mediana 1000 pomiarów SQL wyniosła 3,995 ms, a 95. percentyl 4,778 ms.
- Wykonano testy automatyczne migracji, zapisu wymiany, duplikatów, ESM, ustawień, obsługi CW i komunikacji z udawanym serwerem. Lokalny `rigctld -m 1` zwrócił `RPRT 0` dla ustawienia szybkości, nadania i przerwania.
- Użytkownik potwierdził zakończenie testów ręcznych, zapis QSO i działanie nadawania CW przez radio.

## Workflow follow-up

- Numeracja QSO, definicje zawodów i punktacja w zmianie „Zawody”.
- Skróty na Windows i Linuksie sprawdzane w add-platforms.
