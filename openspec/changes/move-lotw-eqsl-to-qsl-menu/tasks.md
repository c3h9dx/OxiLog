# Zadania

## 1. Import potwierdzeń z rodzajem w poleceniu

- [x] 1.1 Zmienić `Command::ImportConfirmations` na polecenie z `QslSource`, które od razu otwiera asynchroniczny wybór pliku, i dodać teksty „Importuj potwierdzenia LoTW z ADIF…” i „Importuj potwierdzenia eQSL z ADIF…” w `pl.ftl` i `en.ftl` (D2). Weryfikacja: testy scenariuszy „Import potwierdzeń w menu QSL” (od `Message::QslFile`, z dotychczasowymi wpisami w Dzienniku) i „Rezygnacja z wyboru pliku”.
- [x] 1.2 Usunąć okno wyboru rodzaju: `Message::ImportQsl`, `MainDialog::ImportQsl`, `OpenLog.import_dialog`, widok i nieużywane teksty; usunąć albo poprawić testy tego okna w `main_dialogs_tests.rs` i `qsl_print_tests.rs`. Weryfikacja: testy okien dialogowych i zgodności kluczy tłumaczeń przechodzą, a `grep` nie znajduje usuniętych nazw.

## 2. Polecenia serwisów

- [x] 2.1 Zmienić `services::menu_commands` na stałą listę z dostępnością zależną od konta, osobno dla menu QSL i Log → Serwisy (D1, D5). Weryfikacja: testy scenariuszy „Brak otwartego logu”, „Wyłączony serwis”, „Włączenie serwisu”, „LoTW bez TQSL” i „Działanie w toku”; testy, które oczekiwały braku polecenia (LoTW bez TQSL, callbooki), sprawdzają teraz jego niedostępność albo brak poleceń callbooków.

## 3. Menu

- [x] 3.1 Ułożyć menu QSL w `menubar.rs` w trzy grupy, dodać kreski w `Entry` i w `menu_dropdown`, a w menu Log zostawić z serwisów tylko Club Log i usunąć `menu-services-none` (D3, D5). Weryfikacja: testy scenariuszy „Układ menu QSL” (z miejscami kresek), „Import przy wyłączonym serwisie”, „Menu QSL bez logu”, „Menu Log bez importu potwierdzeń” i „Menu Serwisy bez LoTW i eQSL”.
- [x] 3.2 Zbudować te same pozycje w `menu_macos.rs` raz przy instalacji i ustawiać ich tekst i dostępność w `sync` (D4). Weryfikacja: ręcznie na macOS układ z kreskami, zmiana dostępności po włączeniu i wyłączeniu serwisu, zmiana języka oraz wywołanie każdego importu z menu.
- [x] 3.3 Obejrzeć menu QSL w oknie z `OXILOG_MENU_BAR=1` po polsku i po angielsku. Weryfikacja: kreski są widoczne, a żadna nazwa się nie zawija.
- [x] 3.4 Poprawić ścieżki poleceń LoTW i eQSL oraz opis importu w `README.md`, `docs/eqsl.md` i `docs/lotw.md`, a także komentarze w kodzie z „Log → Serwisy”. Weryfikacja: `grep` znajduje „Log → Serwisy” tylko przy Club Log, a „Importuj potwierdzenia…” nigdzie w dokumentacji.

## 4. Club Log w menu Synchronizacja

- [x] 4.1 Przenieść polecenie Club Log z Log → Serwisy do menu Synchronizacja pod kreskę, w `menubar.rs` i `menu_macos.rs`, usunąć podmenu i klucz `menu-services` oraz poprawić `docs/club-log.md` (D5). Weryfikacja: testy scenariuszy „Club Log w menu Synchronizacja”, „Menu Log bez serwisów” i „Brak otwartego logu”; ręcznie układ menu na macOS.

## 5. Sprawdzenie całości

- [x] 5.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate move-lotw-eqsl-to-qsl-menu --strict`. Weryfikacja: wszystkie trzy przechodzą.

## Workflow follow-up

- Wdrożyć na kodzie `add-qsl-label-printing` i archiwizować po niej, bo delta zmienia wymaganie „Zawartość menu QSL” z tamtej zmiany.
