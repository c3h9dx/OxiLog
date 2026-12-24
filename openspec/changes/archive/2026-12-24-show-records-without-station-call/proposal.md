# Propozycja: pokazanie rekordów bez znaku stacji

## Why

Import ADIF w trybie Auto odrzuca cały plik, gdy choć jeden rekord nie ma `STATION_CALLSIGN`. Okno podaje wtedy tylko numer pierwszego takiego rekordu i nie ma przycisku „Pokaż problematyczne”. Operator nie wie, ile jest takich rekordów i które to łączności, więc po poprawieniu jednego trafia na następny.

## What Changes

- **Przycisk przy odmowie:** okno „Import ADIF” po odrzuceniu pliku z powodu braku znaku stacji ma przycisk „Pokaż problematyczne (N)”. Otwiera on znane okno ze wszystkimi rekordami bez `STATION_CALLSIGN`, z kopiowaniem i zapisem do pliku.
- **Komentarz przy rekordzie:** numer rekordu i przyczyna, np. „rekord 17: brak znaku stacji (STATION_CALLSIGN)”.
- **Pełniejszy komunikat:** oprócz numeru pierwszego rekordu podaje liczbę wszystkich rekordów bez znaku stacji. Ta sama treść trafia na pasek stanu i do Dziennika.
- **Bez zmian:** taki plik nadal nie zostawia w logu żadnego QSO ani profilu. Import ze wskazanym profilem nadal go przyjmuje.
- Poza zakresem: import pozostałych rekordów z pominięciem tych bez znaku stacji oraz problematyczne wpisy przy innych błędach importu.

## Capabilities

### New Capabilities

### Modified Capabilities

- `adif-exchange`: odmowa z powodu braku znaku stacji podaje liczbę rekordów i pozwala je pokazać.

## Impact

- `crates/core`: błąd `MissingStationCall` i sprawdzenie w `logbook.rs`.
- `crates/app`: `adif_app.rs`, `state.rs`, okno importu w `ui.rs`, `i18n.rs`, `locales/*.ftl`.
- `README.md`: opis importu i problematycznych wpisów.
- Bez zmian w bazie, ustawieniach i zależnościach.
