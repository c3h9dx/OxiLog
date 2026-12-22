# Tasks

## 1. Zasięg skrótów (D1–D3)

- [x] 1.1 Nowy warunek `contest_keys`. Weryfikacja: test warunku: ramka Log i wyszukiwanie w trybie jednookienkowym, osobne okna Log, Mapa i Band Map, a bez działania Ustawienia, Edycja QSO, okna dialogowe i tryb Standard; test „Skok z okna Log”. Poprawić asercje z `warunki_skrotow_contest`, które opisują stary zasięg.
- [x] 1.2 F1–F8 z każdego okna. Weryfikacja: testy na `App` z kanałem poleceń radia: „Aktywne osobne okno”, „Ustawienia w osobnym oknie”, otwarte okno dialogowe; po F1 z okna Log `entry_active` się nie zmienia, a następny Esc bez nadawania nie czyści New QSO.
- [x] 1.3 Esc przerywa CW w zasięgu `contest_keys`. Weryfikacja: testy: „Przerwanie z innego okna”, „Otwarte okno dialogowe”, osobne okna Ustawienia i Edycja QSO oraz tryb Standard bez przerywania, menu Band Mapy zamyka się pierwsze; istniejące testy Esc przechodzą.

## 2. Przejście na Run i kursor (D4, D5)

- [x] 2.1 Wspólne czyszczenie łączności w Esc i `set_contest_mode`. Weryfikacja: testy: „Przycisk Run”, „Przycisk Run w trybie Run”, „Przejście na S&P”, „Brak zapamiętanego miejsca”, „Przejście na S&P i z powrotem”; test `powrot_do_run` poprawiony tam, gdzie wymaganie się zmieniło.
- [x] 2.2 Kursor w polu znaku po Alt+Q i Alt+U. Weryfikacja: testy: „Skrót w trybie Run”, „Pusty RST odebrany”, „Powrót z innego okna” (aktywny New QSO i zwrócone polecenie fokusu).
- [x] 2.3 README, „Układ Contest w New QSO”: wspólny zasięg skrótów, w tym Esc przerywającego CW, i jego wyjątki, czyszczenie przy przejściu na Run i kursor w polu znaku. Weryfikacja: opis zgodny ze specyfikacją.

## 3. Sprawdzenie całości

- [x] 3.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate widen-contest-shortcuts --strict` bez błędów.
- [x] 3.2 Ręcznie w programie z połączonym clusterem i radiem, w aktywnych zawodach, w trybie jednookienkowym i wielookienkowym: każdy skrót po kliknięciu w Log, Mapę i Cluster, Alt+U z kursorem w filtrze logu, F1 i Esc z innego okna, brak działania w Ustawieniach i Edycji QSO, kursor w polu znaku po Alt+Q i Alt+U. Weryfikacja: wynik potwierdzony przez operatora.
