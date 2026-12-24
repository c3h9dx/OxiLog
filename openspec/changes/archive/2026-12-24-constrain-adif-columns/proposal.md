# Propozycja: kolumny ADIF z ustaloną listą wartości

## Why

Baza pilnuje listy wartości tylko w kolumnach własnej karty QSL. Pozostałe kolumny z wartościami ustalonymi przez ADIF 3.1.8 przyjmują dowolny tekst albo liczbę. Skutek widać przy imporcie: `BAND` 20 z `FREQ` 14.074 daje nieistniejące pasmo „20”, a poprawna częstotliwość trafia do pól dodatkowych. Do pierwszego wydania ograniczenia można dodać bez migracji.

## What Changes

- **Ograniczenia w bazie** dla kolumn z wartościami ADIF:
  - pasma `band` i `band_rx`, propagacja `prop_mode`, kontynent `cont`,
  - `dxcc` i `my_dxcc` 0–999, `cqz` i `my_cq_zone` 1–40, `ituz` i `my_itu_zone` 1–90,
  - `lotw_qsl_rcvd` i `eqsl_qsl_rcvd`: Y, N, R, I, domyślnie N, jak dziś `qsl_rcvd`,
  - `lotw_qsl_sent` i `eqsl_qsl_sent`: Y, N, R, Q, I, domyślnie N,
  - `clublog_qso_upload_status`: Y, N, M albo brak wartości („do wysłania”),
  - `stx` i `srx` od 0,
  - pilnowanie typów we wszystkich tabelach.
- **Pasmo w imporcie ADIF:**
  - sama liczba jest poprawiana na pasmo: najpierw według `FREQ`, a bez niej przez dopisanie `m`,
  - nieznane pasmo jest zastępowane pasmem z `FREQ`,
  - rekord, w którym pasmo i częstotliwość są poprawne, ale niezgodne, jest odrzucany i trafia do problematycznych wpisów.
- **Pasmo w New QSO i Edycji QSO** musi być poprawne i zgodne z częstotliwością. Program niczego tu nie poprawia sam.
- **Potwierdzenia:** import zapisuje w kolumnach wszystkie stany `QSL_RCVD`, `LOTW_QSL_RCVD` i `EQSL_QSL_RCVD`: Y, N, R i I. V jest zapisywane jako Y. Potwierdza nadal tylko Y.
- **Numer 0** w `STX` i `SRX` jest przyjmowany.
- **DXCC i strefy własnej stacji** spoza zakresu są odrzucane w Profilu QSO, a w imporcie zostają polami dodatkowymi.
- **BREAKING:** istniejące logi deweloperskie trzeba utworzyć od nowa.

Poza zakresem:

- ograniczenia dla `mode`, `contest_id`, `state`, `cnty`, `my_state` i `my_cnty`: te listy są otwarte albo zależą od kraju,
- warunki dla dat QSL w bazie: pilnuje ich program,
- wybór stanów R i I w Edycji QSO,
- eksport `JT44` i `PSK2K` jako podemisji.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `adif-exchange`: pasmo w imporcie, stany potwierdzeń, numer 0, zakresy danych stacji oraz eksport stanu N.
- `qso-logging`: poprawność pasma w New QSO i Edycji QSO, numer 0 w polach zawodów.
- `qso-profiles`: zakresy DXCC i stref w Profilu QSO.
- `qsl-confirmations`: stany potwierdzenia inne niż otrzymane.
- `log-storage`: wartości, których pilnuje baza logu.
- `log-sync`: przenoszenie stanów potwierdzeń ze slave.

## Impact

- **Baza:** `crates/core/migrations/sqlite/0001_init.sql`, bez zmiany wersji schematu.
- **Rdzeń** (`crates/core`): `adif/map.rs`, `band.rs`, `logbook.rs`, `model.rs`, `store.rs`, `sync.rs`, `values.rs`.
- **Program** (`crates/app`): `adif_app.rs`, `clublog.rs`, `state.rs`, `sync_api.rs`, `i18n.rs`, `locales/*.ftl`.
- **API synchronizacji:** potwierdzenia jako litera zamiast wartości logicznej.
- **Dokumentacja:** `README.md`, `docs/schema.md`, `docs/sync-api.json`, `docs/review-schematu-adif.md`, `docs/review-adif-3.1.8.csv`.
- **Inne zmiany:** `add-clublog-oqrs` też wprowadza `QSL_RCVD` R i zakłada, że `LOTW_QSL_RCVD` R zostaje polem dodatkowym. Przed jej wdrożeniem trzeba ją dostosować (design D3).
- Bez nowych zależności.
