# Spec Delta

## ADDED Requirements

### Requirement: Pola VUCC w ADIF
Import SHALL przyjmować `VUCC_GRIDS`, `MY_VUCC_GRIDS`, `PROP_MODE`, `BAND_RX`, `FREQ_RX` oraz własne pola `APP_OXILOG_AIRBORNE` i `APP_OXILOG_LASER` (Y albo N) jako pola QSO, a eksport MUST zapisywać je z wartości QSO. Wartość niepoprawna, na przykład lista lokatorów niesąsiadujących albo nieznany `PROP_MODE`, MUST być zachowana jako pole dodatkowe.

#### Scenario: Łączność satelitarna z pliku
- **WHEN** użytkownik importuje rekord z `PROP_MODE` SAT i `VUCC_GRIDS` JO90,JO91
- **THEN** QSO ma propagację SAT i lokatory graniczne JO90,JO91, a raport importu nie wymienia tych pól jako dodatkowych

#### Scenario: Niepoprawna lista graniczna
- **WHEN** użytkownik importuje rekord z `VUCC_GRIDS` JO90,JO92
- **THEN** QSO nie ma lokatorów granicznych, a `VUCC_GRIDS` JO90,JO92 jest zachowane jako pole dodatkowe i wymienione w raporcie importu

#### Scenario: Eksport pól VUCC
- **GIVEN** QSO z propagacją SAT i oznaczeniem stacji w powietrzu
- **WHEN** użytkownik eksportuje log
- **THEN** rekord ma `PROP_MODE` SAT i `APP_OXILOG_AIRBORNE` Y
