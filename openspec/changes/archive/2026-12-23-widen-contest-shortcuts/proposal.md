# Proposal

## Why

Skróty zawodów działają tylko przy aktywnym New QSO, a skoki, Alt+Q i Alt+U także w osobnym oknie Band Map. Kliknięcie w log, mapę albo listę spotów wyłącza je, dopóki operator nie wróci myszą do New QSO. W zawodach okna przegląda się na bieżąco, więc skróty zawodzą wtedy, gdy są potrzebne.

Po powrocie na Run w polach zostaje też stacja z S&P, a kursor zostaje tam, gdzie był. Operator musi sam nacisnąć Esc i wrócić do pola znaku.

## What Changes

- Ctrl/Cmd+↑ i ↓, Alt+Q, Alt+U, F1–F8 i Esc przerywający nadawanie CW tworzą jedną grupę skrótów z tym samym zasięgiem. Działają w trybie Contest niezależnie od tego, które okno albo która ramka programu jest aktywna.
- Cała grupa nie działa przy otwartym oknie dialogowym oraz w Ustawieniach i Edycji QSO.
- Gdy nic nie jest nadawane, a także tam, gdzie grupa nie działa, Esc działa jak dotąd, np. zamyka okno dialogowe.
- Alt+Q i Alt+U zawsze przenoszą kursor do pola znaku, także z innego okna.
- Każde przejście z S&P na Run (Alt+Q, Alt+U albo przycisk Run) czyści pola łączności tak samo jak Esc. Dotyczy to też Alt+Q bez zapamiętanej częstotliwości Run.

Poza zakresem: skróty, gdy aktywny jest inny program, zasięg klawiszy Enter, Tab, PgUp i PgDn, czyszczenie pól przy przejściu na S&P, przerywanie CW przez Alt+U i konfiguracja skrótów.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `qso-entry`: zasięg skrótów zawodów, kursor po Alt+Q i Alt+U, czyszczenie pól przy przejściu na Run.
- `band-map`: skok po stacjach z każdego okna programu.
- `rig-control`: przerywanie CW klawiszem Esc w tym samym zasięgu co pozostałe skróty zawodów.

## Impact

- **Program** (`crates/app/src/app.rs`): warunek działania skrótów, obsługa klawiszy, przejście na Run.
- **Przechwytywanie Alt+Q i Alt+U** (`run_keys.rs`, `ui.rs`): bez zmian, korzysta z tego samego warunku.
- **Rdzeń, baza, ustawienia, teksty interfejsu i zależności:** bez zmian.
- **Dokumentacja:** `README.md`, „Układ Contest w New QSO”.
- **Kolejność:** `improve-contest-entry-mode` i `highlight-contest-entry-errors` zmieniają inne wymagania, ale te same miejsca w `app.rs` i README. Mogą wejść przed tą zmianą albo po niej.
