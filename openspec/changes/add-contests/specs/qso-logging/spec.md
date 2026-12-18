# Spec Delta

## ADDED Requirements

### Requirement: Pola zawodów w QSO
QSO zapisane w trybie Contest SHALL przechowywać wymianę w polach zgodnych z ADIF: raport RST w RST nadanym i odebranym, numer łączności w `STX` i `SRX` jako liczby, a pozostałe pola wymiany w `STX_STRING` i `SRX_STRING` (kilka pól rozdzielonych spacją, w kolejności z definicji). Wartość pola wskazującego pole ADIF (`CQZ`, `ITUZ`, `STATE`) MUST trafiać także do tego pola. QSO MUST mieć `CONTEST_ID` z definicji zawodów.

#### Scenario: CQ WW
- **GIVEN** tryb Contest w CQ WW DX CW, własna strefa 15
- **WHEN** użytkownik zapisuje QSO z JA1ABC z RST odebranym 599 i strefą 25
- **THEN** QSO ma RST nadany i odebrany 599, `STX_STRING` 15, `SRX_STRING` 25, `CQZ` 25 i `CONTEST_ID` CQ-WW-CW

#### Scenario: Numer łączności
- **GIVEN** tryb Contest w SP DX dla stacji spoza Polski, następny numer 7
- **WHEN** użytkownik zapisuje QSO z SP9ABC z RST odebranym 599 i województwem K
- **THEN** QSO ma `STX` 7, pusty `STX_STRING` i `SRX_STRING` K

### Requirement: Edycja pól zawodów
Edycja QSO SHALL pozwalać zmienić numer nadany i odebrany, tekst wymiany nadanej i odebranej oraz `CONTEST_ID`. Numer MUST być liczbą całkowitą dodatnią albo pusty. Zmiana tekstu wymiany MUST NOT zmieniać `CQZ`, `ITUZ` i `STATE`, które edytuje się osobno.

#### Scenario: Poprawka numeru odebranego
- **GIVEN** QSO z `SRX` 123
- **WHEN** użytkownik zmienia w Edycji QSO numer odebrany na 132 i zapisuje
- **THEN** QSO ma `SRX` 132

#### Scenario: Numer niebędący liczbą
- **WHEN** użytkownik wpisuje w Edycji QSO numer odebrany 12A
- **THEN** program nie zapisuje QSO i wskazuje błędne pole
