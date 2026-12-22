# Spec Delta

## MODIFIED Requirements

### Requirement: Dopasowanie profilu w trybie Auto
Auto SHALL dopasować osobno dla każdego przyjmowanego QSO profil w otwartym logu według dokładnej zgodności wszystkich 14 chronionych pól własnej stacji z wymagania „Nadpisanie danych stacji w pojedynczym QSO”. Brak pola MUST być porównywany jak pusta wartość. Gdy nie ma dopasowania, program MUST utworzyć profil z tym zestawem i używać go ponownie dla tego samego zestawu. Pozostałe pola nie uczestniczą w porównaniu.

#### Scenario: Brak referencji ma znaczenie
- **GIVEN** istnieje profil z referencją MY_POTA_REF, a w pliku dwa różne QSO bez tej referencji i z pozostałymi 13 polami zgodnymi z profilem
- **WHEN** operator wybiera Auto i nie ma innego dopasowania
- **THEN** powstaje jeden profil z pustą referencją, oba QSO dziedziczą jego dane, a istniejący profil zachowuje swoją referencję

#### Scenario: Zgodny profil mimo różnej mocy
- **GIVEN** profil pasuje we wszystkich 14 polach, a moc nadana w rekordzie różni się od mocy profilu
- **WHEN** operator importuje rekord w Auto
- **THEN** QSO korzysta z istniejącego profilu i zachowuje moc z rekordu

#### Scenario: Różne własne lokatory graniczne
- **GIVEN** plik ma dwa QSO z tymi samymi danymi stacji, z których tylko jedno ma `MY_VUCC_GRIDS` KN09,KN19
- **WHEN** operator importuje plik w Auto do logu bez profili
- **THEN** powstają dwa profile, a lokatory graniczne KN09,KN19 ma tylko jeden z nich

### Requirement: Propagacja, satelita i pola VUCC w ADIF
Import SHALL przyjmować `PROP_MODE`, `SAT_NAME`, `VUCC_GRIDS`, `MY_VUCC_GRIDS`, `BAND_RX` i `FREQ_RX`, a eksport MUST zapisywać je z wartości efektywnych QSO, gdy nie są puste. `MY_VUCC_GRIDS` MUST być traktowane jak pozostałe dane własnej stacji. Raport importu MUST NOT wymieniać przyjętych pól jako dodatkowych. Wartość niepoprawna, np. lista lokatorów niesąsiadujących albo nieznany `PROP_MODE`, MUST być zachowana jako pole dodatkowe.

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

#### Scenario: Eksport własnych lokatorów granicznych z profilu
- **GIVEN** QSO bez nadpisań, powiązane z profilem o lokatorach granicznych KN09,KN19
- **WHEN** użytkownik eksportuje log
- **THEN** rekord ma `MY_VUCC_GRIDS` KN09,KN19

#### Scenario: Własne lokatory graniczne inne niż w profilu
- **GIVEN** Profil QSO „Dom” bez lokatorów granicznych
- **WHEN** użytkownik importuje do niego jako pierwszy rekord z `MY_VUCC_GRIDS` KN09,KN19
- **THEN** QSO ma nadpisane własne lokatory graniczne KN09,KN19, a Dziennik ma wpis WARN `ADIF import: record 1, profile Dom, MY_VUCC_GRIDS: profile none, imported KN09,KN19`

### Requirement: Sprzeczne pola w rekordzie ADIF
Gdy `FREQ_RX` leży w innym paśmie niż podane w rekordzie `BAND_RX`, import SHALL przyjąć `BAND_RX`, a `FREQ_RX` MUST zachować jako pole dodatkowe. Gdy `VUCC_GRIDS` nie zawiera pierwszych czterech znaków `GRIDSQUARE` z rekordu, import SHALL przyjąć `GRIDSQUARE`, a `VUCC_GRIDS` MUST zachować jako pole dodatkowe. Tak samo MUST działać dla pary `MY_GRIDSQUARE` i `MY_VUCC_GRIDS`.

#### Scenario: Częstotliwość odbioru spoza pasma
- **WHEN** użytkownik importuje rekord z `BAND_RX` 70CM i `FREQ_RX` 145.950
- **THEN** QSO ma pasmo odbioru 70CM bez częstotliwości odbioru, a `FREQ_RX` 145.950 jest polem dodatkowym

#### Scenario: Lokator spoza listy granicznej
- **WHEN** użytkownik importuje rekord z `GRIDSQUARE` JO80 i `VUCC_GRIDS` JO90,JO91
- **THEN** QSO ma lokator JO80 bez lokatorów granicznych, a `VUCC_GRIDS` JO90,JO91 jest polem dodatkowym

#### Scenario: Własny lokator spoza listy granicznej
- **WHEN** użytkownik importuje rekord z `MY_GRIDSQUARE` JO90 i `MY_VUCC_GRIDS` KN09,KN19
- **THEN** QSO ma własny lokator JO90, a `MY_VUCC_GRIDS` KN09,KN19 jest polem dodatkowym
