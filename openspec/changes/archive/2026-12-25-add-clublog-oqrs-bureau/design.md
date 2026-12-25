# Design

## Context

Trzy prawdziwe prośby (dwie do znaku ze `/`, jedna do znaku podstawowego, pobrane 2026-12-24 i 2026-12-25) mają taki układ:

```
ADIF export from Club Log - https://clublog.org
Log export of JW/SP9ABC at Fri, 25 Dec 2026 11:00:27 +0000
Note: this ADIF file is based on the internal records in Club Log ...

This is a QSL REQUEST ADIF from Club Log and contains only QSL requests

<PROGRAMID:8>Club Log
<EOH>
```

| Pole rekordu | Wartość w próbkach | Znaczenie |
|---|---|---|
| `CALL`, `QSO_DATE`, `TIME_ON`, `BAND`, `FREQ`, `RST_*` | jak w logu, czas co do sekundy | QSO z logu operatora |
| `MODE` | `SSB`, gdy log ma `USB` | tylko grupa emisji jest pewna |
| `QSL_SENT`, `QSL_SENT_VIA` | `Q`, `B` | karta do wysłania przez biuro |
| `QSL_RCVD`, `QSL_RCVD_VIA`, `QSLRDATE` | `Y`, `E`, data | prośba elektroniczna, a nie otrzymana karta |
| `EMAIL`, `GRIDSQUARE` | dane proszącego | nieużywane |

- Rekord nie ma `STATION_CALLSIGN`. Znak stacji jest tylko w tekście nagłówka i w nazwie pliku.
- `adif::parse` odrzuca tekst nagłówka i zostawia tylko pola.
- `qsl::plan` dopasowuje potwierdzenia po znaku korespondenta, paśmie, grupie emisji i czasie ±30 min, ale bez znaku stacji.
- `CardState`, `CardVia`, okno druku i problematyczne wpisy już istnieją.

## Goals / Non-Goals

**Goals:**
- Dopasowanie próśb wspólne z importem potwierdzeń, żeby `add-clublog-oqrs` mógł z niego skorzystać.

**Non-Goals:**
- Ogólny import `QSL_SENT` z dowolnego pliku ADIF.
- Zmiana zwykłego importu ADIF i importu potwierdzeń LoTW i eQSL.

## Decisions

### D1. Rozpoznanie pliku i znaku stacji po nagłówku

Funkcja w `oxilog-core` czyta tekst przed `<EOH>`. Wymaga frazy `QSL REQUEST ADIF from Club Log` oraz wiersza `Log export of <znak> at `. Znak stacji to tekst między nimi, wielkimi literami. Brak któregokolwiek z tych elementów daje błąd i brak zmian. Działa to przed dopasowaniem, a `adif::parse` zostaje bez zmian.

Dzięki frazie zwykły eksport logu nie wstawi setek kart do kolejki.

Odrzucone:
- znak z nazwy pliku: użytkownik i przeglądarka mogą ją zmienić, a `/` jest w niej zamienione na `_`,
- pytanie o znak: łatwo o pomyłkę, a wszystkie próbki mają go w nagłówku.

### D2. Które rekordy są prośbą przez biuro

Prośbą jest rekord z `QSL_SENT` Q i `QSL_SENT_VIA` B, bez rozróżniania wielkości liter. Pozostałe, np. direct z pliku „Bureau and direct”, są liczone jako pominięte. Nie są problematycznymi wpisami, bo nic w nich nie jest błędne.

### D3. Dopasowanie

Wybór najlepszego QSO z `qsl::plan` staje się wspólną funkcją. Dla próśb kandydatami są tylko QSO, których efektywny znak stacji (`qso_effective`) jest równy znakowi z nagłówka. Wiersz ma też bieżący stan i drogę karty.

Kolejna prośba pasująca do tego samego QSO jest liczona jako „bez zmian”. W imporcie potwierdzeń jedno QSO pasuje do jednego rekordu, ale tu powtórzona prośba o tę samą kartę nie jest problemem.

### D4. Zmiana karty

| Karta w logu | Po imporcie | Licznik |
|---|---|---|
| N, R | Q, a pusta droga → B | dodana do kolejki |
| Q z pustą drogą | Q, droga B | uzupełniona droga |
| Q z drogą | bez zmian | bez zmian |
| Y, I | bez zmian | bez zmian |

- **Q zamiast R:** okno druku pokazuje tylko Q, a operator i tak może tam wyłączyć kartę z druku albo cofnąć stan w Edycji QSO.
- **Droga już ustawiona zostaje:** ktoś mógł poprosić także direct, a zamiana na biuro wysłałaby kartę niewłaściwą drogą.
- **`QSL_RCVD` nieruszone:** `Y` z pliku fałszywie potwierdziłoby QSO do DXCC i dyplomów.

Zapis jest jedną transakcją. `UPDATE` powtarza warunek na bieżący stan i drogę, więc zmiana zrobiona w międzyczasie (np. karta oznaczona jako wysłana) nie zostanie cofnięta. Stany wysłania do serwisów się nie zmieniają. SQLite i PostgreSQL dostają tę samą metodę `Store`.

### D5. Polecenie w menu QSL

Polecenie jest zaraz pod „Drukuj karty…”, w tej samej grupie, bo dotyczy własnych kart, a nie serwisu. Nie wymaga włączonego Club Log ani tokenu. Dostępność jest taka jak przy importach potwierdzeń (`needs_log`, `needs_online`). Jedno użycie wczytuje jeden plik, czyli jeden znak stacji.

### D6. Raport i Dziennik

Raport korzysta z `show_report` i `Problem`, a po zmianie kart program odświeża listę QSO i kolejkę w otwartym oknie druku. Komunikaty paska stanu trafiają do Dziennika jak dotąd. Tylko do Dziennika idzie wpis DEBUG:

`Club Log OQRS file: station JW/SP9ABC, 3 record(s), 2 queued, 0 route filled, 0 unchanged, 1 skipped, 0 unmatched`

Żaden wpis nie zawiera adresu e-mail z pliku. Problematyczne wpisy pokazują rekord ze wszystkimi polami, tak jak przy innych importach, ale tylko w oknie.

## Risks / Trade-offs

- [Club Log zmieni tekst nagłówka] → Import odmówi z komunikatem, zamiast zgadywać znak stacji. Poprawka dotyczy jednej funkcji.
- [Nie ma próbki prośby direct] → Rekord bez `B` jest pomijany, więc nieznany zapis niczego nie zmieni.
- [Użytkownik wczyta ten plik poleceniem „Importuj potwierdzenia LoTW z ADIF…”, które przyjmie `QSL_RCVD` Y] → Poza zakresem; `docs/qsl.md` ostrzega, którego polecenia użyć.
- [Prośba zostaje otwarta w Club Log po wydruku] → Ponowny import nie zmienia kart wysłanych; dokumentacja przypomina o zamknięciu prośby na stronie.
