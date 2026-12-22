# Propozycja: propagacja, odbiór i lokatory graniczne w New QSO, Edycji QSO i profilu

## Why

`add-vucc-award` dodał do QSO sześć pól: propagację, satelitę, pasmo i częstotliwość odbioru oraz lokatory graniczne obu stacji. W Edycji QSO da się zmienić tylko dwa pierwsze, a w New QSO żadnego. Łączność satelitarną trzeba więc po zapisie poprawiać, a pozostałe pola wypełnia tylko import albo LoTW.

## What Changes

- **New QSO w układzie Standard:** nowa rozwijana sekcja z propagacją, satelitą, częstotliwością i pasmem odbioru oraz lokatorami granicznymi korespondenta.
- **Po zapisie QSO:** propagacja, satelita, częstotliwość i pasmo odbioru zostają na następną łączność, jak częstotliwość i emisja. Lokatory graniczne korespondenta się czyszczą. Nagłówek zwiniętej sekcji pokazuje ustawione wartości.
- **Edycja QSO:** dochodzą częstotliwość i pasmo odbioru oraz lokatory graniczne korespondenta. Propagacja i satelita już tam są.
- **Profil QSO:** własne lokatory graniczne (`MY_VUCC_GRIDS`) stają się polem profilu, na tej samej zasadzie co własny lokator. QSO je dziedziczy, a przy powiązanym profilu są w New QSO i Edycji QSO tylko do odczytu.
- **BREAKING, import Auto:** dopasowanie profilu porównuje 14 pól własnej stacji zamiast 13. Rekordy różniące się tylko `MY_VUCC_GRIDS` trafią do różnych profili.
- **Sprawdzanie przy zapisie:** niepoprawna lista graniczna, lista bez lokatora i częstotliwość odbioru z innego pasma niż podane blokują zapis z komunikatem.
- **Przeniesienie z `add-vucc-qth-scope`:** edycja `BAND_RX`, `FREQ_RX` i `VUCC_GRIDS` przechodzi do tej zmiany. Tam zostaje zakres QTH.
- Poza zakresem: nowe pola w układzie Contest, lista satelitów do wyboru, częstotliwość odbioru z radia (split) i nowe kolumny w oknie Log.

## Capabilities

### New Capabilities

### Modified Capabilities

- `qso-entry`: sekcja propagacji i odbioru w układzie Standard, pola zachowywane po zapisie, pasmo odbioru z częstotliwości, zachowanie po wybraniu spotu.
- `qso-logging`: dane odbioru i lokatory graniczne w Edycji QSO, reguły ich poprawności, `MY_VUCC_GRIDS` wśród pól własnej stacji.
- `qso-profiles`: lokatory graniczne własnej stacji w Profilu QSO.
- `adif-exchange`: `MY_VUCC_GRIDS` jako dana własnej stacji w imporcie i eksporcie oraz w dopasowaniu Auto.

## Impact

- **Baza:** kolumna `my_vucc_grids` w `qso_profile` (`0001_init.sql`) i dziedziczenie w widoku `qso_effective` (`0008_adif_extra.sql`), bez nowej migracji i bez zmiany wersji schematu. **Istniejące logi deweloperskie trzeba utworzyć od nowa**, np. przez eksport i import ADIF.
- **`crates/core`:** lista pól stacji, model, walidacja, `store.rs`, `adif/map.rs`, dane do VUCC.
- **`crates/app`:** New QSO, Edycja QSO, teksty pl/en. Edytor profilu i sekcja danych stacji biorą nowe pole z listy pól stacji.
- **Wysyłka do LoTW, eQSL i Club Log:** listy wysyłanych pól bez zmian. QSO wpisane jako satelitarne trafi do LoTW z propagacją i satelitą.
- **Dokumentacja:** README, `docs/awards.md`, `docs/schema.md`, `docs/review-schematu-adif.md`, `docs/review-adif-3.1.8.csv`, `docs/dyplomy_krotkofalarskie.md`.
- **Inne zmiany:** `add-vucc-qth-scope` trzeba wdrożyć po tej zmianie.
