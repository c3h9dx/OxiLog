# Projekt

## Context

Okno „Zawody” to `ContestPicker` w `contest_app.rs`. `toggle_contest` wczytuje definicje, a `select_contest` wchodzi od razu w zawody aktywnego profilu albo otwiera okno. `choose_contest` podpowiada profil z poprzedniej sesji. `accept_contest` tworzy nowy profil, gdy `picker.profile` jest `None`, i kopiuje dane stacji z aktywnego profilu. Potem `update_contest` aktywuje profil i ustawia `active_contest`.

Kod zakłada, że wejście następuje z trybu Standard: zapisuje bieżący profil, filtr i sortowanie jako stan do przywrócenia. Nazwy profili nie muszą być w bazie unikalne.

## Goals / Non-Goals

**Goals:**

- Jedno okno i jedna droga tworzenia profilu dla obu poleceń.
- Poprawny powrót do Standard po kilku zawodach z rzędu.

**Non-Goals:**

- Zmiany w `crates/core`: tworzenie i aktywowanie profilu już istnieje.
- Pamiętanie okna „Nowe zawody” po ponownym uruchomieniu.

## Decisions

### D1. To samo okno z polem `new_only`

`ContestPicker` dostaje pole `new_only: bool`. Gdy jest ustawione, okno ma tytuł „Nowe zawody”, nie pokazuje listy profili, a `choose_contest` zostawia `profile` równe `None`. Zatwierdzanie działa wtedy bez zmian, bo `None` oznacza nowy profil. `ContestProfile` jest przy `new_only` pomijane, żeby spóźniony komunikat nie wskazał istniejącego profilu.

Odrzucone: osobne okno dialogowe. Powieliłoby widok, rozmiar, zamykanie i obsługę błędów.

### D2. Polecenie `Command::NewContest`

- Wymaga otwartego logu i nic nie robi, gdy trwa wejście w zawody (`contest_pending`).
- Przy zamkniętym oknie wczytuje definicje od nowa, jak `toggle_contest`, i otwiera okno z pominięciem `select_contest`.
- Przy otwartym oknie, które nie jest zajęte, ustawia `new_only`, czyści `profile` i przenosi okno na wierzch. Zajęte okno tylko przenosi na wierzch.
- W menu stoi pod przełącznikiem trybu, przed eksportem Cabrillo, na pasku i w menu macOS. Bez skrótu, bo to rzadka czynność.

W `toggle_contest` sprawdzenie otwartego okna musi być przed wyjściem z zawodów. Dziś okno nie może być otwarte w trybie Contest, a po tej zmianie może.

### D3. Stan do przywrócenia

Gdy `active_contest` istnieje w chwili wejścia w nowe zawody:

- `previous_profile` nowej sesji to `previous_profile` dotychczasowej sesji z `contest_sessions`, a nie profil starych zawodów;
- `previous_filter` i `previous_sort` zostają, jeśli już są zapisane.

Bez tego powrót do Standard zostawiłby operatora w profilu starych zawodów z filtrem na ten profil. Obie reguły są w jednym miejscu, wspólnym dla wejścia z istniejącym i nowym profilem.

`update_contest` na końcu wychodzi z zawodów, gdy aktywny profil różni się od profilu `active_contest`. Nowe `active_contest` jest ustawiane wcześniej w tym samym wywołaniu, więc przejście nie uruchamia tego wyjścia. Pilnuje tego test. Zapóźnione QSO starego profilu odrzuca istniejący warunek na `contest_rows`.

### D4. Nazwa

`choose_contest` składa nazwę z nazwy zawodów i roku, a gdy jest zajęta w `log.profiles`, dodaje numer od 2, jak import ADIF. Operator może wpisać nazwę zajętą, bo baza na to pozwala i Ustawienia też. Reguła działa w obu wersjach okna.

### D5. Dziennik

Bez nowych rodzajów wpisów. Wczytanie definicji i wejście w zawody (`Contest mode: <contest>, profile "<name>"`) mają już wpisy INFO, a błąd zapisu profilu idzie dotychczasową drogą błędów. Testy sprawdzają je dla nowego polecenia.

## Risks / Trade-offs

- [Profil powstaje, ale jego aktywowanie się nie udaje] → profil zostaje w logu, jak w dotychczasowym oknie; operator widzi błąd i dotychczasowe zawody trwają. Ponowne „Rozpocznij” utworzyłoby drugi profil, co jest widoczne na liście profili.
- [Kopia danych stacji z profilu starych zawodów] → pola stacji są takie same, a `CONTEST_ID` jest nadpisywany, więc nic nie przechodzi ze starych zawodów.
- [Niedokończony wpis w New QSO przy zmianie zawodów] → znak zostaje, a grupy wymiany są czyszczone, jak przy każdym wejściu w zawody.
