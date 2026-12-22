# Tasks

## 1. Wybór stacji (D1, D2)

- [x] 1.1 W `bandmap.rs` dodać funkcję wybierającą następną stację z listy spotów, ukrytych numerów, filtra, pasma, punktu wyjścia i warunku duplikatu. Weryfikacja: testy: skok w górę i w dół, „Dwie stacje na jednej częstotliwości”, „Koniec listy”, „Filtr emisji”, „Stacja poza widocznym zakresem”, spot wyczyszczony, spot bez emisji, inne pasmo, wybrany spot zaokrąglony przez radio o 5 Hz, ręczne przestrojenie o ponad 100 Hz.

## 2. Skrót w trybie Contest (D3, D4)

- [x] 2.1 Metoda `jump_spot`, wspólna metoda przerywania CW i skrót w `on_event`. Weryfikacja: testy na `App` z kanałem poleceń radia: „Skok w górę”, „Szybkie kolejne skoki”, „Skok bez radia”, „Duplikat po drodze”, „Skok w trybie Run” (najpierw zatrzymanie nadawania, potem przestrojenie), „Brak stacji w trybie Run”; istniejący test przerywania CW klawiszem Esc przechodzi.
- [x] 2.2 Warunki działania skrótu. Weryfikacja: testy na `App`: „Tryb Standard”, „Otwarte okno Operator”, otwarte inne okno dialogowe, zamknięta Band Mapa, zdarzenie z osobnego okna Band Map w trybie wielookienkowym i z okna Log (bez skoku).
- [x] 2.3 README, „Układ Contest w New QSO”: skrót, które stacje obejmuje, przejście na S&P i to, że skok zastępuje niezapisany wpis. Weryfikacja: opis zgodny ze specyfikacją.

## 3. Run i S&P (D5–D7)

- [x] 3.1 Pamięć miejsca Run i `set_contest_mode` użyte w `SetRunMode`, `ToggleRun` i skoku. Weryfikacja: testy na `App`: „Kilka skoków z Run”, „Nowe miejsce Run”, zapamiętanie po przycisku S&P i po `ToggleRun`, kasowanie przy zmianie zawodów, logu i wyjściu z Contest.
- [x] 3.2 Komunikaty powrotu do Run i przełączenia trybu. Weryfikacja: testy na `App` z kanałem poleceń radia: wszystkie scenariusze „Powrót do Run”, powrót bez radia, przerwanie CW przed przestrojeniem, „Przejście na S&P i z powrotem”.
- [x] 3.3 Przechwytywanie Alt+Q i Alt+U: widżet na Windows i Linuksie, monitor zdarzeń na macOS, wspólny warunek działania; usunąć skrót Ctrl+R z `on_event`. Weryfikacja: testy rozpoznawania skrótu (Alt, Ctrl+Alt, Shift, inne litery) i warunku działania (Contest, Standard, otwarty dialog, inne okno); „Dawny skrót”; test widżetu: znak nie trafia do pola tekstowego. Kompilację na Windows i Linuksie sprawdza GitHub Actions po wysłaniu gałęzi przez użytkownika.
- [x] 3.4 README, „Układ Contest w New QSO”: Alt+Q i Alt+U zamiast Ctrl+R, kiedy program zapamiętuje miejsce Run i że Alt+Q czyści wpis. Weryfikacja: opis zgodny ze specyfikacją.

## 4. Sprawdzenie całości

- [x] 4.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-contest-bandmap-jump --strict` bez błędów.
- [x] 4.2 Ręcznie w programie z połączonym clusterem i radiem, w aktywnych zawodach, w trybie jednookienkowym i wielookienkowym: skoki w obu kierunkach z kursorem w polu znaku i w grupie odebranej, przytrzymany skrót, skok podczas nadawania CQ i powrót Alt+Q, Alt+Q i Alt+U z kursorem w polu znaku na macOS z układem polskim i US. Weryfikacja: wynik potwierdzony przez operatora.
