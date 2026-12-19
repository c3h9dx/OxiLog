# Propozycja

## Dlaczego

Błędy i informacje programu pojawiają się tylko na pasku stanu, a następny komunikat zastępuje poprzedni. Nie da się sprawdzić, co działo się chwilę wcześniej, a ostrzeżenia, np. o nadpisaniu danych profilu przez WSJT-X, nie mają gdzie trafić. Diagnostyka radia jest dostępna tylko przez zmienną środowiskową `HLOG_RIG_DEBUG` i wyłącznie na konsoli.

## Co się zmienia

- Dodać dziennik programu w pamięci z wpisami o poziomach DEBUG, INFO, WARN i ERROR. Dziennik nie jest zapisywany w żadnym pliku i znika po zamknięciu programu.
- Każdy wpis trafia też na standardowe wyjście błędów (konsolę).
- Komunikaty paska stanu trafiają do dziennika: błędy jako ERROR, informacje jako INFO. Pasek stanu działa jak dotychczas i nadal pokazuje ostatni komunikat.
- Dodać okno „Dziennik” w menu Okno. Okno jest zawsze osobnym oknem systemowym, także w trybie jednookienkowym, i działa bez otwartego logu. Ma filtr progu poziomu: DEBUG, INFO, WARN, ERROR.
- Wpisy DEBUG powstają tylko po uruchomieniu programu z argumentem `--debug`. Argument zastępuje zmienną `HLOG_RIG_DEBUG`, a odczyty stanu radia stają się wpisami DEBUG.
- Pierwszy argument wywołania bez `--` pozostaje ścieżką logu do otwarcia. Dziś `hlog --debug` próbowałby otworzyć plik `--debug`.

## Możliwości

### Nowe możliwości

- `app-log` — dziennik programu, jego wyjście na konsolę i okno Dziennik z filtrem poziomu.

### Zmieniane możliwości

Brak. Zachowanie paska stanu i okien roboczych się nie zmienia.

## Wpływ

- `crates/app`: nowy moduł dziennika, wpisy z `Core::info` i `Core::error`, nowy rodzaj okna, pozycja w menu Okno (macOS i pasek menu Windows/Linux), odczyt argumentów wywołania, tłumaczenia PL/EN.
- `crates/app/src/rig.rs`: `HLOG_RIG_DEBUG` zastąpione wpisami DEBUG.
- Zmiana `wsjtx-inherit-profile-fields` zapisuje ostrzeżenie o nadpisaniu profilu jako wpis WARN tego dziennika, więc wymaga wcześniejszego wdrożenia tej zmiany.
- README: opis okna Dziennik i argumentu `--debug`.
