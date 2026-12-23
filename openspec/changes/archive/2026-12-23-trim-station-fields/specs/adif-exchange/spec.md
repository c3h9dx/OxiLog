# Spec Delta

## MODIFIED Requirements

### Requirement: Dopasowanie profilu w trybie Auto
Auto SHALL dopasować osobno dla każdego przyjmowanego QSO profil w otwartym logu według dokładnej zgodności wszystkich 16 pól własnej stacji z wymagania „Nadpisanie danych stacji w pojedynczym QSO”. Brak pola MUST być porównywany jak pusta wartość. Gdy nie ma dopasowania, program MUST utworzyć profil z tym zestawem i używać go ponownie dla tego samego zestawu. Moc i pola dodatkowe nie uczestniczą w porównaniu.

#### Scenario: Brak referencji ma znaczenie
- **GIVEN** istnieje profil z referencją MY_POTA_REF, a w pliku dwa różne QSO bez tej referencji i z pozostałymi 15 polami zgodnymi z profilem
- **WHEN** operator wybiera Auto i nie ma innego dopasowania
- **THEN** powstaje jeden profil z pustą referencją, oba QSO dziedziczą jego dane, a istniejący profil zachowuje swoją referencję

#### Scenario: Zgodny profil mimo różnej mocy
- **GIVEN** profil pasuje we wszystkich 16 polach, a dwa rekordy z pliku mają różne `TX_PWR`
- **WHEN** operator importuje plik w Auto
- **THEN** oba QSO korzystają z istniejącego profilu, a każde ma moc ze swojego rekordu

#### Scenario: Różne własne lokatory graniczne
- **GIVEN** plik ma dwa QSO z tymi samymi danymi stacji, z których tylko jedno ma `MY_VUCC_GRIDS` KN09,KN19
- **WHEN** operator importuje plik w Auto do logu bez profili
- **THEN** powstają dwa profile, a lokatory graniczne KN09,KN19 ma tylko jeden z nich

#### Scenario: Różny inny program
- **GIVEN** plik ma dwa QSO z tymi samymi danymi stacji, z których tylko jedno ma `MY_SIG` WCA i `MY_SIG_INFO` SP-00123
- **WHEN** operator importuje plik w Auto do logu bez profili
- **THEN** powstają dwa profile, a WCA i SP-00123 ma tylko jeden z nich

## ADDED Requirements

### Requirement: Moc w ADIF
Import SHALL przyjmować `TX_PWR` jako moc QSO, w Auto i przy wskazanym profilu, a eksport MUST zapisywać `TX_PWR`, gdy QSO ma moc. Wartość, która nie jest liczbą nieujemną, MUST zostać polem dodatkowym. Różnica mocy MUST NOT powodować ostrzeżenia o różnicy od profilu.

#### Scenario: Import i eksport mocy
- **WHEN** użytkownik importuje do profilu „Dom” rekord z `TX_PWR` 5.5 i eksportuje log
- **THEN** QSO ma moc 5,5 W, raport nie wymienia `TX_PWR` jako pola dodatkowego, a rekord w nowym pliku ma `TX_PWR` 5.5

#### Scenario: Moc tekstem
- **WHEN** użytkownik importuje rekord z `TX_PWR` QRP
- **THEN** QSO nie ma mocy, a `TX_PWR` QRP jest polem dodatkowym i wraca w eksporcie

### Requirement: Nieobsługiwane dane stacji w ADIF
Program nie obsługuje `MY_RIG`, `MY_ANTENNA`, `MY_LAT`, `MY_LON` ani `MY_ALTITUDE`. Import SHALL zachować je jako pola dodatkowe QSO i wymienić w raporcie, a eksport MUST zapisać je z wartościami takimi jak w pliku. Pola te MUST NOT wpływać na wybór profilu.

#### Scenario: Sprzęt i współrzędne z innego programu
- **GIVEN** plik z rekordem z `MY_RIG` IC-7300, `MY_ANTENNA` Dipole, `MY_LAT` N050 03.900, `MY_LON` E019 56.400 i `MY_ALTITUDE` 219
- **WHEN** użytkownik importuje plik w Auto i eksportuje log
- **THEN** raport wymienia te pięć pól jako dodatkowe, a rekord w nowym pliku ma je z tymi samymi wartościami

#### Scenario: Różny sprzęt w jednym profilu
- **GIVEN** plik z dwoma QSO z tymi samymi danymi stacji i różnym `MY_RIG`
- **WHEN** użytkownik importuje plik w Auto do logu bez profili
- **THEN** powstaje jeden profil, a każde QSO ma swoje `MY_RIG` w polach dodatkowych
