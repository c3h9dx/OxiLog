## MODIFIED Requirements

### Requirement: Import pliku ADIF
Import pliku `.adi` SHALL oferować Auto i wybór jednego profilu dla całego pliku. Przy wskazanym profilu jawnie podana, poprawna wartość różna od profilu MUST być nadpisaniem w QSO; wartość zgodna lub nieobecna dziedziczy z profilu. Brak STATION_CALLSIGN jest dopuszczalny w tym trybie. Operatorem jest OPERATOR z rekordu lub brak operatora. Czas pochodzi z QSO_DATE i TIME_ON (UTC).

#### Scenario: Import z danymi stacji
- **GIVEN** Profil QSO „Dom” z lokatorem stacji JO82
- **WHEN** użytkownik importuje z Profilem „Dom” rekord z `CALL` DL1ABC, `QSO_DATE` 20240501, `TIME_ON` 1830, `BAND` 20m, `MODE` CW i `MY_GRIDSQUARE` JO90
- **THEN** w logu jest QSO z DL1ABC 2024-05-01 18:30 UTC na 20M w CW, w Profilu „Dom”, z lokatorem stacji JO90 oznaczonym jako nadpisany

#### Scenario: Operator z pliku
- **GIVEN** rekord z polem `OPERATOR` SP9ABC
- **WHEN** użytkownik importuje plik
- **THEN** QSO ma operatora SP9ABC niezależnie od operatora bieżącej sesji

#### Scenario: Ostrzeżenie o zachowanej różnicy
- **WHEN** wskazany profil ma JO82, a zapisany rekord zawiera MY_GRIDSQUARE JO90
- **THEN** konsola i Dziennik zawierają WARN, np. `ADIF import: record 1, profile Dom, MY_GRIDSQUARE: profile JO82, imported JO90`; inne pole zgodne lub nieobecne nie generuje ostrzeżenia

## ADDED Requirements

### Requirement: Dopasowanie profilu w trybie Auto
Auto SHALL dopasować osobno dla każdego przyjmowanego QSO profil w otwartym logu według dokładnej zgodności wszystkich 13 chronionych pól własnej stacji z wymagania „Nadpisanie danych stacji w pojedynczym QSO”. Brak pola MUST być porównywany jak pusta wartość. Gdy nie ma dopasowania, program MUST utworzyć profil z tym zestawem i używać go ponownie dla tego samego zestawu. Pozostałe pola nie uczestniczą w porównaniu.

#### Scenario: Brak referencji ma znaczenie
- **GIVEN** istnieje profil z referencją MY_POTA_REF, a w pliku dwa różne QSO bez tej referencji i z pozostałymi 12 polami zgodnymi z profilem
- **WHEN** operator wybiera Auto i nie ma innego dopasowania
- **THEN** powstaje jeden profil z pustą referencją, oba QSO dziedziczą jego dane, a istniejący profil zachowuje swoją referencję

#### Scenario: Zgodny profil mimo różnej mocy
- **GIVEN** profil pasuje we wszystkich 13 polach, a moc nadana w rekordzie różni się od mocy profilu
- **WHEN** operator importuje rekord w Auto
- **THEN** QSO korzysta z istniejącego profilu i zachowuje moc z rekordu

### Requirement: Brak znaku stacji w Auto odrzuca cały plik
Przed przyjęciem pliku Auto MUST sprawdzić STATION_CALLSIGN we wszystkich rekordach, również pomijanych później jako duplikaty. Brak lub pusty znak w dowolnym rekordzie MUST odrzucić cały import z informacją o polu i numerze rekordu. Odmowa i błąd zapisu MUST pozostawić liczbę QSO i profili bez zmian.

#### Scenario: Ostatni rekord bez znaku stacji
- **GIVEN** pierwszy rekord wymaga nowego profilu, a ostatni zawiera CALL i OPERATOR, lecz nie STATION_CALLSIGN
- **WHEN** operator rozpoczyna Auto
- **THEN** program zgłasza brak STATION_CALLSIGN w ostatnim rekordzie, zapisuje błąd ERROR i nie zapisuje żadnego profilu ani QSO

#### Scenario: Ponowienie ze wskazaniem profilu
- **WHEN** operator ponawia import tego samego poprawnego poza brakiem STATION_CALLSIGN pliku, wskazując profil
- **THEN** import przyjmuje rekordy zgodnie ze zwykłymi regułami walidacji i duplikatów, a brakujący znak stacji pochodzi ze wskazanego profilu
