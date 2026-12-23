# Design

## Context

Motywacja: proposal.md, „Why”. Stan, który wyznacza rozwiązanie:

- `main_view` rysuje w oknie głównym, od dołu: informacje o logu, raport, import potwierdzeń, import ADIF, eksport ADIF, eksport SOTA, Cabrillo, wybór zawodów i Operator. W trybie wielookienkowym okna dialogowe Ustawień i Edycja QSO mają własne okna systemowe.
- Okna dialogowe otwierają się z różnych miejsc: od razu w `run`, po wyborze pliku (`AdifImportFile`), po odpowiedzi rdzenia (Operator, raporty) i po odpowiedzi serwisu (`service_uploaded`).
- `log.focus_operator` zamienia się w `after_update` na `operation::focus(OPERATOR_ID)`. Ta operacja wybiera pole wewnątrz okna, ale nie uaktywnia okna systemowego.
- `window::gain_focus` w winit nic nie robi dla okna zminimalizowanego. Na macOS uaktywnia też cały program ponad innymi. `window::minimize(id, false)` dla okna niezminimalizowanego nic nie zmienia.
- `App::focused` zna aktywne okno programu, ale tylko na macOS. Zdarzenia `Focused` i `Unfocused` przychodzą na każdym systemie.
- Ponowne `ToggleWorkMode` przy otwartym wyborze zawodów tworzy go od nowa.

## Goals / Non-Goals

**Goals:**

- Jedno miejsce dla wszystkich okien dialogowych okna głównego, także przyszłych przyczyn otwarcia.

**Non-Goals:**

- Zmiana miejsca, w którym okna dialogowe są rysowane.
- Zmiana `raise` dla okien systemowych, np. Ustawień.

## Decisions

### D1. Wykrywanie otwarcia

Funkcja `main_dialogs()` zwraca, które okna dialogowe okna głównego są otwarte. `main_dialog_focus`, wołane z `after_update`, porównuje je z zapamiętanymi: nowo otwarte okno oznacza prośbę o uaktywnienie okna głównego. Brak zmiany niczego nie robi, więc użytkownik może przejść do innego okna przy otwartym oknie dialogowym. Zamknięcie okna, które odsłania drugie pod spodem, też nie jest otwarciem; dlatego porównywany jest cały zbiór, a nie najwyższe okno.

Raport może zastąpić poprzedni bez zamykania okna, więc jego pokazanie oznacza osobno `show_report`.

W trybie wielookienkowym prośba zwraca kolejno `minimize(main_id, false)` i `gain_focus(main_id)`; fokus pola Operator idzie po nich. W trybie jednookienkowym prośba jest pomijana.

Rozważone: `gain_focus` w każdym miejscu otwarcia. To kilkanaście miejsc i łatwo pominąć następne.

### D2. Ponowne polecenie

`run` po poleceniu, które otwiera okno dialogowe okna głównego, także ustawia prośbę, a `after_update` spełnia ją, gdy jakieś okno dialogowe jest otwarte. Import ADIF robi to tylko w trakcie trwającego importu; w pozostałych przypadkach otwiera, jak dziś, wybór pliku.

`ChangeOperator` przy otwartym wyborze ustawia `focus_operator` i nie wysyła żądania. `ToggleWorkMode` przy otwartym wyborze zawodów nie tworzy go od nowa.

### D3. Raporty

Raport przychodzi po czasie zależnym od sieci albo rozmiaru logu. Gdy `focused` jest puste, prośba z powodu raportu czeka na najbliższe zdarzenie `Focused` dowolnego okna. Przepada, gdy do tego czasu nie ma otwartego okna dialogowego. Pozostałe prośby są spełniane od razu, bo wynikają z działania użytkownika przed chwilą, a zaraz po systemowym oknie wyboru pliku `focused` może być jeszcze puste.

`focused` przestaje być ograniczone do macOS.

### D4. Bez wpisów w Dzienniku

Uaktywnienie okna to zachowanie interfejsu. Import, eksport, wybór operatora i zmiana trybu mają już swoje wpisy.

## Risks / Trade-offs

- [Raport przerywa pisanie w innym oknie OxiLoga] → Raport i tak blokuje okno główne i skróty zawodów, więc musi być widoczny.
- [Włączenie multi-op w Ustawieniach przenosi użytkownika do okna głównego] → Bez wyboru operatora nie da się zapisać QSO.
- [Na Linuksie część środowisk nie pozwala programowi samemu uaktywnić okna, np. Wayland] → Ograniczenie systemu; tak samo działa dziś otwieranie Ustawień z menu.
- [Testy sprawdzają zwrócone polecenia, a nie okna systemowe] → Ręczne sprawdzenie w programie.
