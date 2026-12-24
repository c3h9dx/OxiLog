# Spec Delta

## ADDED Requirements

### Requirement: Poprawność pasma
New QSO i Edycja QSO MUST odmówić zapisu i wskazać pole, gdy pasmo nie jest pasmem ADIF albo częstotliwość leży w innym paśmie ADIF niż podane. Wielkość liter MUST NOT mieć znaczenia. Program MUST NOT poprawiać wpisanego pasma. Częstotliwość bez pasma oraz częstotliwość spoza wszystkich pasm ADIF MUST być dozwolone.

#### Scenario: Pasmo bez jednostki
- **WHEN** operator wpisuje w New QSO pasmo 20 bez częstotliwości i zapisuje
- **THEN** zapis jest zablokowany, program wskazuje pole pasma, a w polu nadal jest 20

#### Scenario: Nieznane pasmo w Edycji QSO
- **GIVEN** zapisane QSO na 20M
- **WHEN** użytkownik zmienia w Edycji QSO pasmo na 11M i zapisuje
- **THEN** QSO pozostaje bez zmian, a program wskazuje pole pasma

#### Scenario: Pasmo niezgodne z częstotliwością
- **GIVEN** zapisane QSO na 20M z częstotliwością 14025 kHz
- **WHEN** użytkownik zmienia w Edycji QSO samo pasmo na 40M i zapisuje
- **THEN** QSO pozostaje bez zmian, a program podaje, że częstotliwość leży w innym paśmie

#### Scenario: Małe litery
- **WHEN** operator zapisuje w New QSO QSO z pasmem 70cm bez częstotliwości
- **THEN** QSO ma pasmo 70CM

#### Scenario: Sama częstotliwość
- **WHEN** operator zapisuje QSO z częstotliwością 27205 kHz i pustym pasmem
- **THEN** QSO jest zapisane bez pasma

## MODIFIED Requirements

### Requirement: Edycja pól zawodów
Edycja QSO SHALL pozwalać zmienić numer nadany i odebrany oraz tekst wymiany nadanej i odebranej. Numer MUST być liczbą całkowitą nieujemną albo pusty. Zmiana tekstu wymiany MUST NOT zmieniać `CQZ`, `ITUZ`, `STATE`, `GRIDSQUARE` i `CNTY`, które edytuje się osobno.

#### Scenario: Poprawka numeru odebranego
- **GIVEN** QSO z `SRX` 123
- **WHEN** użytkownik zmienia w Edycji QSO numer odebrany na 132 i zapisuje
- **THEN** QSO ma `SRX` 132

#### Scenario: Numer zero
- **GIVEN** QSO z `SRX` 123
- **WHEN** użytkownik zmienia w Edycji QSO numer odebrany na 0 i zapisuje
- **THEN** QSO ma `SRX` 0

#### Scenario: Numer ujemny
- **WHEN** użytkownik wpisuje w Edycji QSO numer odebrany -1
- **THEN** program nie zapisuje QSO i wskazuje błędne pole

#### Scenario: Numer niebędący liczbą
- **WHEN** użytkownik wpisuje w Edycji QSO numer odebrany 12A
- **THEN** program nie zapisuje QSO i wskazuje błędne pole

#### Scenario: Poprawka lokatora w tekście wymiany
- **GIVEN** QSO z `SRX_STRING` JO62QM i lokatorem korespondenta JO62QM
- **WHEN** użytkownik zmienia w Edycji QSO tylko tekst wymiany odebranej na JO63QM i zapisuje
- **THEN** QSO ma `SRX_STRING` JO63QM i nadal lokator korespondenta JO62QM
