# Design

## Context

Motywacja: proposal.md, „Why”. Stan, który wyznacza rozwiązanie:

- `App::contest_keys(id)` jest wspólnym warunkiem skoku, Alt+Q i Alt+U. Wymaga `entry_active` w oknie z New QSO albo osobnego okna Band Map. Korzystają z niego widżet `RunKeys`, który owija zawartość każdego okna, i znacznik monitora zdarzeń na macOS.
- F1–F8 i przerywanie CW klawiszem Esc mają w `on_event` własny warunek: okno główne i `entry_active`.
- `entry_active` decyduje też, czy Esc w polu tekstowym czyści New QSO. `Message::SendCwMacro` ustawia je na prawdę.
- `top_dialog` zna wszystkie okna dialogowe poza wyborem zawodów i oknem Operator. W trybie jednookienkowym obejmuje Ustawienia i Edycję QSO, w wielookienkowym nie, bo to osobne okna.
- `Entry::clear_contact` ustawia `focus_call`. `after_update` przenosi wtedy kursor do pola znaku i uzupełnia puste raporty domyślnymi.
- `set_contest_mode` jest jedynym miejscem zmiany Run i S&P.

## Goals / Non-Goals

**Goals:**

- Jeden warunek zasięgu dla wszystkich skrótów zawodów.
- Jedno czyszczenie łączności dla Esc i przejścia na Run.

**Non-Goals:**

- Skróty systemowe działające poza programem: wymagają uprawnień na macOS i mogą kolidować z innymi programami.
- Zmiana znaczenia `entry_active` dla Esc i Enter.

## Decisions

### D1. Zasięg

`contest_keys(id)` przestaje sprawdzać `entry_active` i rodzaj okna. Odrzuca tylko osobne okna Ustawienia i Edycja QSO; pozostałe warunki (Contest, aktywne zawody, brak okna dialogowego) zostają. Widżet i monitor macOS dostają nowy zasięg bez zmian w `run_keys.rs`.

Ustawienia i Edycja QSO są wyłączone, bo w trybie jednookienkowym są oknami dialogowymi i skrót nie może działać inaczej zależnie od trybu okien.

### D2. F1–F8

Gałąź klawiszy F używa `contest_keys(id)` i woła `send_cw` bezpośrednio, bez `Message::SendCwMacro`. Komunikat ustawia `entry_active`, więc F1 naciśnięte w filtrze logu sprawiłoby, że następny Esc wyczyści New QSO. Przyciski F1–F8 nadal wysyłają komunikat.

F1–F8 przestają działać przy otwartym oknie dialogowym, np. z informacjami o logu; dziś działają. Wspólny warunek jest prostszy, a w oknie dialogowym komunikat byłby zwykle pomyłką.

### D3. Esc

Gałąź przerywania CW używa `contest_keys(id)` razem z `cw_sending()`, bez własnych wyjątków. Przy oknie dialogowym i w Ustawieniach Esc trafia więc do dotychczasowej obsługi, czyli zamyka okno dialogowe.

Otwarte menu Band Mapy nadal zamyka się pierwsze, bo wymaga tego specyfikacja `band-map`; kolejność gałęzi się nie zmienia.

### D4. Czyszczenie przy przejściu na Run

Operacja z gałęzi Esc (`clear_contact` i skasowanie `contest_rcvd`) staje się metodą. `set_contest_mode` woła ją, gdy przy aktywnych zawodach tryb zmienia się z S&P na Run. Obejmuje to Alt+Q, Alt+U i przycisk. `return_to_run` nie czyści już samo, tylko po zmianie trybu stroi radio, jeśli jest zapamiętane miejsce.

Alt+U i przycisk Run nie przerywają nadawanego CW: częstotliwość się nie zmienia, więc komunikat nadal ma sens.

### D5. Kursor w polu znaku

Alt+Q i Alt+U kończą się wspólną metodą: `focus_entry()` (okno albo ramka New QSO) i operacja fokusu na polu znaku. Nie ustawiają `focus_call`, bo `after_update` uzupełniłoby przy tym puste raporty, a przejście na S&P nie może zmieniać pól. Przy przejściu na Run `focus_call` ustawia już czyszczenie.

Przytrzymany Alt+U nadal liczy się raz. Kliknięcie przycisku S&P nie przenosi kursora.

### D6. Bez wpisów w Dzienniku

Zmiana Run i S&P oraz skróty to zwykła praca w formularzu, bez wpisów także dziś. Błędy radia zapisuje istniejąca obsługa radia.

## Risks / Trade-offs

- [Przypadkowe Alt+U albo kliknięcie Run kasuje niezapisany wpis] → Zamierzone; opisane w README.
- [Na macOS w Contest Option+Q i Option+U nie wpiszą znaków specjalnych w innych polach, np. w filtrze logu] → Układ polski nie ma polskich liter na tych klawiszach. W Ustawieniach, Edycji QSO, oknach dialogowych i trybie Standard Option działa jak zwykle.
- [Przy otwartym oknie dialogowym, w Ustawieniach i po przejściu na Standard w trakcie nadawania Esc nie przerwie CW; dziś w oknie głównym przerywa] → Decyzja użytkownika: jeden zasięg dla całej grupy. Okno dialogowe zamyka pierwszy Esc, a następny przerywa nadawanie.
- [F1–F8 naciśnięte podczas przeglądania innego okna uruchomią nadawanie] → O to chodzi w zmianie; Esc przerywa w tym samym zasięgu.
- [Alt+U w trakcie pisania w innym oknie zabiera kursor do New QSO] → Wymaganie użytkownika.
