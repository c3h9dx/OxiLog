## MODIFIED Requirements

### Requirement: Pola zawodów w QSO
QSO zapisane w trybie Contest SHALL przechowywać wymianę w polach zgodnych z ADIF: raport RST w RST nadanym i odebranym, numer łączności w `STX` i `SRX` jako liczby, a pozostałe pola wymiany w `STX_STRING` i `SRX_STRING` (kilka pól rozdzielonych spacją, w kolejności z definicji). Wartość pola wskazującego pole ADIF (`CQZ`, `ITUZ`, `STATE`, `GRIDSQUARE`, `CNTY`) MUST trafiać także do tego pola.

#### Scenario: CQ WW
- **GIVEN** tryb Contest w CQ WW DX CW, własna strefa 15 i profil z identyfikatorem CQ-WW-CW
- **WHEN** użytkownik zapisuje QSO z JA1ABC z RST odebranym 599 i strefą 25
- **THEN** QSO ma RST nadany i odebrany 599, `STX_STRING` 15, `SRX_STRING` 25, `CQZ` 25 i `CONTEST_ID` CQ-WW-CW

#### Scenario: Numer łączności
- **GIVEN** tryb Contest w SP DX dla stacji spoza Polski, następny numer 7
- **WHEN** użytkownik zapisuje QSO z SP9ABC z RST odebranym 599 i województwem K
- **THEN** QSO ma `STX` 7, pusty `STX_STRING` i `SRX_STRING` K

#### Scenario: Zapis kodu funkcyjnego IARU HF
- **GIVEN** tryb Contest w IARU HF i odebrana wymiana R1
- **WHEN** operator zapisuje QSO
- **THEN** QSO ma `SRX_STRING` R1, a kod R1 nie jest zapisywany jako strefa `ITUZ` z wymiany

#### Scenario: Odebrany lokator
- **GIVEN** tryb Contest w zawodach z numerem i lokatorem w wymianie, pasmo 2M
- **WHEN** operator zapisuje QSO z DL1ABC z odebraną grupą „015 JO62QM”
- **THEN** QSO ma `SRX` 15, `SRX_STRING` JO62QM i lokator korespondenta JO62QM, a w VUCC na 144 MHz JO62 jest zrobiony

#### Scenario: Lokator wpisany przed wejściem w zawody
- **GIVEN** w New QSO w trybie Standard wpisano lokator JO90, a potem włączono zawody z lokatorem w wymianie
- **WHEN** operator zapisuje QSO z odebranym lokatorem JO62QM
- **THEN** QSO ma lokator korespondenta JO62QM

#### Scenario: Odebrany kod gminy
- **GIVEN** tryb Contest w PGA-TEST
- **WHEN** operator zapisuje QSO z SP8OOB z odebraną grupą `001KS01`
- **THEN** QSO ma `SRX` 1, `SRX_STRING` KS01 i `CNTY` KS01

### Requirement: Edycja pól zawodów
Edycja QSO SHALL pozwalać zmienić numer nadany i odebrany oraz tekst wymiany nadanej i odebranej. Numer MUST być liczbą całkowitą dodatnią albo pusty. Zmiana tekstu wymiany MUST NOT zmieniać `CQZ`, `ITUZ`, `STATE`, `GRIDSQUARE` i `CNTY`, które edytuje się osobno.

#### Scenario: Poprawka numeru odebranego
- **GIVEN** QSO z `SRX` 123
- **WHEN** użytkownik zmienia w Edycji QSO numer odebrany na 132 i zapisuje
- **THEN** QSO ma `SRX` 132

#### Scenario: Numer niebędący liczbą
- **WHEN** użytkownik wpisuje w Edycji QSO numer odebrany 12A
- **THEN** program nie zapisuje QSO i wskazuje błędne pole

#### Scenario: Poprawka lokatora w tekście wymiany
- **GIVEN** QSO z `SRX_STRING` JO62QM i lokatorem korespondenta JO62QM
- **WHEN** użytkownik zmienia w Edycji QSO tylko tekst wymiany odebranej na JO63QM i zapisuje
- **THEN** QSO ma `SRX_STRING` JO63QM i nadal lokator korespondenta JO62QM
