# lotw Specification

## Purpose

Określa współpracę OxiLog z ARRL Logbook of the World: wybór lokalizacji stacji i certyfikatu z TQSL, podpis i wysyłkę QSO oraz pobieranie raportu potwierdzeń LoTW.

## Requirements

### Requirement: Propagacja i dane odbioru w wysyłce do LoTW
Rekord QSO przekazywany do podpisu SHALL zawierać propagację, nazwę satelity oraz pasmo i częstotliwość odbioru, gdy QSO je ma.

#### Scenario: Wysłanie łączności satelitarnej
- **GIVEN** QSO do wysłania z propagacją SAT, satelitą RS-44, pasmem 2M i pasmem odbioru 70CM
- **WHEN** użytkownik wysyła oczekujące QSO do LoTW
- **THEN** rekord przekazany do podpisu ma `PROP_MODE` SAT, `SAT_NAME` RS-44 i `BAND_RX` 70cm

### Requirement: Niepełne dane satelity przy wysyłce do LoTW
Program SHALL odrzucić bez podpisu QSO z propagacją SAT bez nazwy satelity i QSO z nazwą satelity bez propagacji SAT. QSO satelitarne, którego dane odrzuca TQSL, np. z nieznaną nazwą satelity, SHALL być odrzucone z przyczyną od TQSL. Odrzucone QSO MUST zostać do wysłania, z przyczyną w raporcie, i MUST NOT zatrzymywać wysyłki pozostałych QSO.

#### Scenario: Brak nazwy satelity
- **GIVEN** 3 QSO do wysłania dobrane do lokalizacji „Dom”, z których jedno ma propagację SAT bez nazwy satelity
- **WHEN** użytkownik wysyła oczekujące QSO do LoTW, a LoTW przyjmuje plik
- **THEN** 2 QSO mają stan „wysłane”, a trzecie nadal „do wysłania”, z informacją w raporcie o braku nazwy satelity

#### Scenario: Satelita nieznany TQSL
- **GIVEN** 3 QSO do wysłania dobrane do lokalizacji „Dom”, z których jedno ma propagację SAT i satelitę „XYZ”, którego TQSL nie zna
- **WHEN** użytkownik wysyła oczekujące QSO do LoTW, a LoTW przyjmuje plik
- **THEN** 2 QSO mają stan „wysłane”, a trzecie nadal „do wysłania”, z przyczyną od TQSL w raporcie
