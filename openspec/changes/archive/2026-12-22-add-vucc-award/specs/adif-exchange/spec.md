# Spec Delta

## ADDED Requirements

### Requirement: Propagacja, satelita i pola VUCC w ADIF
Import SHALL przyjmować `PROP_MODE`, `SAT_NAME`, `VUCC_GRIDS`, `MY_VUCC_GRIDS`, `BAND_RX` i `FREQ_RX` jako pola QSO, a eksport MUST zapisywać je z wartości QSO, gdy nie są puste. Raport importu MUST NOT wymieniać przyjętych pól jako dodatkowych. Wartość niepoprawna, np. lista lokatorów niesąsiadujących albo nieznany `PROP_MODE`, MUST być zachowana jako pole dodatkowe.

#### Scenario: Łączność satelitarna z pliku
- **WHEN** użytkownik importuje rekord z `PROP_MODE` SAT, `SAT_NAME` RS-44 i `VUCC_GRIDS` JO90,JO91
- **THEN** QSO ma propagację SAT, satelitę RS-44 i lokatory graniczne JO90,JO91, a raport importu nie wymienia tych pól jako dodatkowych

#### Scenario: Niepoprawna lista graniczna
- **WHEN** użytkownik importuje rekord z `VUCC_GRIDS` JO90,JO92
- **THEN** QSO nie ma lokatorów granicznych, a `VUCC_GRIDS` JO90,JO92 jest zachowane jako pole dodatkowe i wymienione w raporcie importu

#### Scenario: Eksport nowych pól
- **GIVEN** QSO z propagacją SAT, satelitą RS-44 i pasmem odbioru 70CM
- **WHEN** użytkownik eksportuje log
- **THEN** rekord ma `PROP_MODE` SAT, `SAT_NAME` RS-44 i `BAND_RX` 70cm

### Requirement: Sprzeczne pola w rekordzie ADIF
Gdy `FREQ_RX` leży w innym paśmie niż podane w rekordzie `BAND_RX`, import SHALL przyjąć `BAND_RX`, a `FREQ_RX` MUST zachować jako pole dodatkowe. Gdy `VUCC_GRIDS` nie zawiera pierwszych czterech znaków `GRIDSQUARE` z rekordu, import SHALL przyjąć `GRIDSQUARE`, a `VUCC_GRIDS` MUST zachować jako pole dodatkowe.

#### Scenario: Częstotliwość odbioru spoza pasma
- **WHEN** użytkownik importuje rekord z `BAND_RX` 70CM i `FREQ_RX` 145.950
- **THEN** QSO ma pasmo odbioru 70CM bez częstotliwości odbioru, a `FREQ_RX` 145.950 jest polem dodatkowym

#### Scenario: Lokator spoza listy granicznej
- **WHEN** użytkownik importuje rekord z `GRIDSQUARE` JO80 i `VUCC_GRIDS` JO90,JO91
- **THEN** QSO ma lokator JO80 bez lokatorów granicznych, a `VUCC_GRIDS` JO90,JO91 jest polem dodatkowym
