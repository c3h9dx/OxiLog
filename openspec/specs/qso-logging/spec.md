# qso-logging Specification

## Purpose

Określa, jak program zapisuje łączności (QSO) oraz jak dane stacji w QSO wynikają z Profilu QSO, z możliwością nadpisania ich w pojedynczej łączności.

## Requirements

### Requirement: Zapis QSO
Program SHALL zapisywać QSO zawierające co najmniej znak korespondenta, datę i czas w UTC, pasmo lub częstotliwość, emisję oraz raporty RST nadany i odebrany. Znak korespondenta, data i czas, pasmo lub częstotliwość oraz emisja MUST być wypełnione.

#### Scenario: Zapis kompletnego QSO
- **WHEN** użytkownik wpisuje znak DL1ABC, częstotliwość 14.025 MHz, emisję CW, RST 599/579 i zapisuje QSO
- **THEN** program zapisuje QSO z tymi danymi i czasem UTC chwili zapisu

#### Scenario: Brak znaku korespondenta
- **WHEN** użytkownik próbuje zapisać QSO bez znaku korespondenta
- **THEN** program odmawia zapisu i wskazuje brakujące pole

### Requirement: Dziedziczenie danych stacji z Profilu QSO
Pola danych stacji w QSO (znak stacji i wszystkie pola stacji Profilu QSO, w tym moc) SHALL domyślnie przyjmować wartości z powiązanego Profilu QSO. Wartość ta MUST pozostać powiązana z profilem, a nie skopiowana, tak żeby późniejsza edycja profilu ją zmieniała.

#### Scenario: QSO dziedziczy referencję
- **GIVEN** aktywny Profil QSO z referencją SOTA SP/BZ-001
- **WHEN** użytkownik zapisuje QSO bez zmiany danych stacji
- **THEN** QSO ma referencję SOTA SP/BZ-001 pochodzącą z profilu

### Requirement: Nadpisanie danych stacji w pojedynczym QSO
Program SHALL pozwalać nadpisać w pojedynczym QSO dowolne pole danych stacji. Nadpisana wartość MUST zostać zapisana w QSO i MUST NOT zmieniać się przy edycji Profilu QSO.

#### Scenario: Nadpisanie lokatora
- **GIVEN** aktywny Profil QSO z lokatorem KN09ab
- **WHEN** użytkownik zmienia w QSO lokator na KN09ac i zapisuje je
- **THEN** QSO ma lokator KN09ac, a Profil QSO nadal ma lokator KN09ab

#### Scenario: Nadpisanie mocy
- **GIVEN** aktywny Profil QSO z mocą 100 W
- **WHEN** użytkownik zapisuje QSO z mocą 10 W
- **THEN** QSO ma moc 10 W, a kolejne QSO bez zmiany mocy mają moc 100 W z profilu

### Requirement: Wartość efektywna pola
Wartością efektywną pola danych stacji SHALL być wartość nadpisana w QSO, a gdy jej brak — wartość z powiązanego Profilu QSO. Program MUST pokazywać wartości efektywne i odróżniać wizualnie pola nadpisane od dziedziczonych.

#### Scenario: Rozróżnienie pól w podglądzie QSO
- **GIVEN** QSO z nadpisanym lokatorem i dziedziczonym znakiem stacji
- **WHEN** użytkownik otwiera podgląd tego QSO
- **THEN** program pokazuje oba pola z ich wartościami efektywnymi i oznacza lokator jako nadpisany

### Requirement: Cofnięcie nadpisania w pojedynczym QSO
Program SHALL pozwalać usunąć nadpisanie wybranego pola w pojedynczym QSO, tak że pole znów dziedziczy wartość z Profilu QSO.

#### Scenario: Powrót do wartości z profilu
- **GIVEN** QSO z lokatorem nadpisanym na KN09ac i Profil QSO z lokatorem KN09ab
- **WHEN** użytkownik usuwa nadpisanie lokatora w tym QSO
- **THEN** QSO ma lokator KN09ab dziedziczony z profilu
