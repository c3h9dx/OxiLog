# Spec Delta

## ADDED Requirements

### Requirement: Dane kwalifikacji VUCC w Edycji QSO
Edycja QSO SHALL pozwalać ustawić i wyczyścić pasmo odbioru (`BAND_RX`), częstotliwość odbioru (`FREQ_RX`) i lokatory graniczne korespondenta (`VUCC_GRIDS`). Zapis MUST być zablokowany z komunikatem błędu, gdy lista graniczna jest niepoprawna albo nie zawiera lokatora QSO oraz gdy częstotliwość odbioru leży poza podanym pasmem odbioru.

#### Scenario: Lokatory graniczne z karty
- **GIVEN** QSO na 2M z lokatorem JO90
- **WHEN** operator wpisuje w Edycji QSO lokatory graniczne JO90,JO91, zaznacza otrzymaną kartę QSL i zapisuje
- **THEN** w VUCC na 144 MHz potwierdzone są JO90 i JO91, a eksport ADIF zawiera `VUCC_GRIDS` JO90,JO91

#### Scenario: Niesąsiadujące pola
- **WHEN** operator wpisuje lokatory graniczne JO90,JO92 i zapisuje
- **THEN** zapis jest zablokowany, a Edycja QSO pokazuje błąd listy granicznej

#### Scenario: Częstotliwość odbioru spoza pasma
- **WHEN** operator ustawia pasmo odbioru 70CM i częstotliwość odbioru 145,950 MHz i zapisuje
- **THEN** zapis jest zablokowany, a Edycja QSO pokazuje błąd częstotliwości odbioru

#### Scenario: Inne pasmo odbioru
- **GIVEN** QSO na 2M zaliczone w VUCC, bez propagacji
- **WHEN** operator ustawia w Edycji QSO pasmo odbioru 70CM i zapisuje
- **THEN** QSO nie liczy się w VUCC
