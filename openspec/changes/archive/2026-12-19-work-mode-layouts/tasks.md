# Zadania

## 1. Układy trybu pracy

- [x] 1.1 Dodać `contest_single_layout` i `contest_multi_layout` w `Settings` (D1) oraz tryb pracy w `Workspace` z `set_work_mode`, wczytaniem i zapisem czterech układów (D2, D4, D5). Testy w `windows.rs`: przełączenie zachowuje osobne otwarte okna i prostokąty, pierwsze wejście kopiuje układ Standard, Ustawienia, Edycja QSO i Dziennik przechodzą bez zmian, zapis i odczyt `settings.ron` (także stary plik bez nowych pól).
- [x] 1.2 Przełączać układ w `App::after_update` po zmianie `settings.work_mode` (D3), w obu trybach okien. Testy w `app.rs`: wejście w zawody i wyjście z nich odtwarza okna i ramki każdego trybu pracy, w trybie wielookienkowym otwiera i zamyka okna systemowe.

## 2. Dokumentacja i sprawdzenie

- [x] 2.1 Opisać w README (sekcja „Układ Contest w New QSO” albo „Ustawienia”) osobne układy okien trybu Standard i Contest. Sprawdzić ręcznie w obu trybach okien: różne zestawy okien w Standard i Contest, powrót zachowuje układ Standard, ponowne uruchomienie w trybie Contest odtwarza układ Contest.
