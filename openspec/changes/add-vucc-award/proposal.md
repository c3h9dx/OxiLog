# Propozycja dodania VUCC do okna Dyplomy

## Why

OxiLog przechowuje lokator korespondenta, ale okno Dyplomy nie pokazuje postępu VUCC. Operator potrzebuje osobnych liczników Maidenhead dla poszczególnych pasm i łączności satelitarnych, z rozróżnieniem lokatora z logu i lokatora potwierdzonego.

## What Changes

- Po WAS na liście w oknie Dyplomy pojawi się **VUCC**. Widok pokaże unikalne czteroznakowe lokatory, WKD, CFD, progi i następne wyróżnienie osobno dla każdego pasma oraz Satellite.
- Wynik obejmuje wszystkie QSO w logu i jest oznaczony jako wstępny, bo OxiLog nie sprawdza jeszcze zakresu własnych QTH. QSO bez własnego lokatora są pokazane jako wymagające uzupełnienia.
- Liczenie korzysta z pól ADIF `VUCC_GRIDS`, `MY_VUCC_GRIDS`, `PROP_MODE`, `BAND_RX` i `FREQ_RX` oraz z własnych pól `APP_OXILOG_AIRBORNE` i `APP_OXILOG_LASER`. QSO dostaje na nie własne kolumny, a import i eksport ADIF zapisują je jako pola QSO, a nie jako pola dodatkowe.
- Import LoTW zachowa lokatory z potwierdzenia osobno od lokatora w logu, także dla QSO potwierdzonych wcześniej.
- Łączność na granicy pól może zaliczyć kilka lokatorów. OxiLog pokaże liczbę QSO wymagających uzupełnienia danych, w tym potwierdzeń LoTW i kart bez lokatora.
- Tabela pasm obejmie pasma ADIF od 33CM do SUBMM, żeby rozpoznawać pasmo z częstotliwości także na mikrofalach.
- Poza zakresem tej zmiany (zmiana `add-vucc-card-qth-scope`): wpisywanie lokatorów ze sprawdzonej karty, edycja danych kwalifikacji VUCC w Edycji QSO oraz wybór i poświadczenie zakresu własnych QTH. Poza zakresem obu zmian: składanie wniosków i pobieranie przyznanych kredytów ARRL i FFMA.

## Capabilities

### New Capabilities

### Modified Capabilities

- `awards` — widok VUCC, zasady kwalifikacji QSO, podsumowania per pasmo lub Satellite i oznaczenie wyniku wstępnego.
- `qsl-confirmations` — lokatory z potwierdzenia LoTW przechowywane osobno od lokatora wpisanego w logu.
- `adif-exchange` — pola VUCC i własne pola `APP_OXILOG_*` przyjmowane i eksportowane jako pola QSO.

## Impact

- `crates/core` — tabela pasm, parser lokatorów, kolumny VUCC w `qso` i ich import oraz eksport ADIF, tabela lokatorów potwierdzeń dopisana do istniejącego schematu (`0001_init.sql`, widok w `0008_adif_extra.sql`) bez nowej migracji (istniejące logi deweloperskie trzeba utworzyć od nowa), zbiorczy odczyt danych do VUCC i zapis lokatorów przy imporcie LoTW.
- `crates/app` — stan i widok VUCC w oknie Dyplomy, wczytywanie w tle z unieważnianiem oraz teksty pl/en.
- `docs/awards.md` — opis liczenia VUCC i poprawka listy rzeczy, których OxiLog jeszcze nie liczy.
- Bazą dla delty `awards` są kolejno `add-awards`, `add-reference-awards` i `add-zone-continent-state-awards`. W dniu przygotowania propozycji ich wymagania są w deltach zmian. Przy scalaniu specyfikacji zachować tę kolejność przed zastosowaniem delty VUCC. Zmiana `add-vucc-card-qth-scope` opiera się na tej zmianie.
- Reguły liczenia opisuje [dokument dyplomów](../../../docs/dyplomy_krotkofalarskie.md).
