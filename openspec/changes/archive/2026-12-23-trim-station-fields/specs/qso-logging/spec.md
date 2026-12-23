# Spec Delta

## MODIFIED Requirements

### Requirement: Dziedziczenie danych stacji z Profilu QSO
Pola danych stacji w QSO (znak stacji i wszystkie pola stacji Profilu QSO) SHALL domyślnie przyjmować wartości z powiązanego Profilu QSO. Wartość ta MUST pozostać powiązana z profilem, a nie skopiowana, tak żeby późniejsza edycja profilu ją zmieniała.

#### Scenario: QSO dziedziczy referencję
- **GIVEN** aktywny Profil QSO z referencją SOTA SP/BZ-001
- **WHEN** użytkownik zapisuje QSO bez zmiany danych stacji
- **THEN** QSO ma referencję SOTA SP/BZ-001 pochodzącą z profilu

### Requirement: Nadpisanie danych stacji w pojedynczym QSO
Przy powiązanym profilu New QSO i Edycja QSO MUST pokazywać tylko do odczytu wszystkie pola własnej stacji: STATION_CALLSIGN, CONTEST_ID, MY_GRIDSQUARE, MY_VUCC_GRIDS, MY_CITY, MY_DXCC, MY_CQ_ZONE, MY_ITU_ZONE, MY_STATE, MY_CNTY, MY_SOTA_REF, MY_POTA_REF, MY_WWFF_REF, MY_IOTA, MY_SIG i MY_SIG_INFO. Ręczny zapis MUST zachować istniejące wyjątki importu. W QSO bez profilu pola własnej stacji pozostają edytowalne.

#### Scenario: Nadpisanie lokatora
- **GIVEN** aktywny Profil QSO z lokatorem KN09ab
- **WHEN** użytkownik otwiera dane stacji w New QSO lub Edycji QSO
- **THEN** własny lokator KN09ab jest tylko do odczytu, a lokator korespondenta pozostaje edytowalny

#### Scenario: Nadpisanie mocy
- **GIVEN** aktywny Profil QSO
- **WHEN** użytkownik zapisuje QSO z mocą 10 W
- **THEN** QSO ma moc 10 W, a jego dane stacji nadal pochodzą z profilu bez nadpisań

#### Scenario: Inny program z profilu
- **GIVEN** aktywny Profil QSO z `MY_SIG` WCA i `MY_SIG_INFO` SP-00123
- **WHEN** użytkownik zapisuje QSO w New QSO i otwiera je w Edycji QSO
- **THEN** QSO ma WCA i SP-00123 dziedziczone z profilu, pokazane tylko do odczytu

#### Scenario: Własne lokatory graniczne z profilu
- **GIVEN** aktywny Profil QSO z lokatorami granicznymi KN09,KN19
- **WHEN** użytkownik zapisuje QSO w New QSO i otwiera je w Edycji QSO
- **THEN** QSO ma własne lokatory graniczne KN09,KN19 dziedziczone z profilu, pokazane tylko do odczytu

#### Scenario: Własne lokatory graniczne w QSO bez profilu
- **GIVEN** QSO bez powiązanego profilu
- **WHEN** użytkownik wpisuje w Edycji QSO własne lokatory graniczne KN09,KN29 i zapisuje
- **THEN** zapis jest zablokowany, a Edycja QSO pokazuje błąd listy granicznej

### Requirement: Zapis QSO z LoggedADIF
OxiLog SHALL zapisać poprawne LoggedADIF z czasem ADIF w logu i z profilem aktywnymi w chwili odbioru. Przy profilu wszystkie pola własnej stacji MUST dziedziczyć jego wartości, również puste. Bez profilu program MUST zapisać dane stacji z rekordu i puste powiązanie.

#### Scenario: Zapis z aktywnym profilem
- **GIVEN** otwarty log i aktywny Profil QSO „Dom”
- **WHEN** WSJT-X przesyła `LoggedADIF` z poprawnym QSO FT8, którego czas różni się od czasu odbioru
- **THEN** QSO pojawia się w Logu z profilem „Dom” i czasem z ADIF

#### Scenario: Dane stacji zgodne z profilem
- **GIVEN** aktywny Profil QSO „Dom” ze znakiem SP9XYZ i lokatorem JO90
- **WHEN** WSJT-X przesyła `LoggedADIF` ze `STATION_CALLSIGN` SP9XYZ i `MY_GRIDSQUARE` JO90
- **THEN** QSO nie ma nadpisań tych pól, a znak i lokator stacji pochodzą z profilu „Dom”

#### Scenario: Dane stacji różne od profilu
- **GIVEN** aktywny Profil QSO „Dom” ze znakiem SP9XYZ i lokatorem JO90
- **WHEN** WSJT-X przesyła `LoggedADIF` ze `STATION_CALLSIGN` SP9XYZ i `MY_GRIDSQUARE` JO90AB
- **THEN** QSO dziedziczy lokator JO90 oraz znak stacji z profilu

#### Scenario: Zapis bez aktywnego profilu
- **GIVEN** otwarty log bez aktywnego profilu
- **WHEN** WSJT-X przesyła poprawne `LoggedADIF` z własnym znakiem i lokatorem
- **THEN** QSO otrzymuje `profile_id = NULL` i zachowuje znak stacji oraz lokator z ADIF

### Requirement: Ostrzeżenie o nadpisaniu profilu przez WSJT-X
Po zapisie program SHALL zgłosić WARN dla jawnej różnicy między danymi stacji WSJT-X a profilem. Wpis MUST podać znak korespondenta, czas, profil, pola i obie wartości: zachowaną z profilu i pominiętą z rekordu. Moc nie jest daną profilu i MUST NOT powodować ostrzeżenia. Przykład treści: `WSJT-X station data differs from profile …; kept profile MY_GRIDSQUARE=JO90 (received JO90AB)`.

#### Scenario: Lokator różny od profilu
- **GIVEN** aktywny Profil QSO „Dom” z lokatorem JO90
- **WHEN** WSJT-X przesyła `LoggedADIF` dla JA1ABC z `MY_GRIDSQUARE` JO90AB
- **THEN** program zapisuje QSO i wypisuje ostrzeżenie WARN z JA1ABC, czasem QSO, profilem „Dom” i polem `MY_GRIDSQUARE` z wartościami JO90AB i JO90

#### Scenario: Dane zgodne albo brak profilu
- **WHEN** QSO z WSJT-X nie zawiera wartości różniących się od profilu albo nie ma powiązanego profilu
- **THEN** program nie wypisuje ostrzeżenia

### Requirement: Dane stacji po zmianie profilu
Po zapisaniu QSO z innym profilem wszystkie pola własnej stacji SHALL pochodzić z nowego profilu. Ich wcześniejsze wyjątki z importu MUST zniknąć: zachowanie wyjątków przy ręcznym zapisie dotyczy tylko zapisu bez zmiany profilu. Moc QSO MUST zostać bez zmian.

#### Scenario: Wyjątek z importu
- **GIVEN** QSO w profilu „Dom” z wyjątkiem lokatora JO91 i profil „Wakacje” z lokatorem JO82
- **WHEN** użytkownik przenosi QSO do profilu „Wakacje”
- **THEN** QSO dziedziczy lokator JO82 bez oznaczenia wyjątku

#### Scenario: Nadpisana moc
- **GIVEN** QSO z mocą 5 W w profilu „Dom” i profil „Wakacje” z `MY_SIG` WCA
- **WHEN** użytkownik przenosi QSO do profilu „Wakacje”
- **THEN** QSO ma moc 5 W i `MY_SIG` WCA z profilu

## ADDED Requirements

### Requirement: Moc w QSO
QSO SHALL móc zawierać moc nadawania w watach (ADIF `TX_PWR`). Pole jest opcjonalne i należy tylko do QSO: program MUST NOT brać go z Profilu QSO ani z poprzedniego QSO. Pole MUST być edytowalne w New QSO w układzie Standard i w Edycji QSO, także w QSO z profilem. Wartość MUST być liczbą nieujemną, z kropką albo przecinkiem dziesiętnym; przy innej program MUST odmówić zapisu i wskazać pole.

#### Scenario: Moc wpisana przy QSO
- **GIVEN** aktywny Profil QSO
- **WHEN** użytkownik wpisuje w New QSO moc 10, zapisuje QSO, a potem zapisuje kolejne bez wpisywania mocy
- **THEN** pierwsze QSO ma moc 10 W, a drugie nie ma mocy

#### Scenario: Poprawka mocy w Edycji QSO
- **GIVEN** QSO w profilu „Dom” z mocą 100 W
- **WHEN** użytkownik zmienia w Edycji QSO moc na „5,5” i zapisuje QSO
- **THEN** QSO ma moc 5,5 W i nadal dziedziczy dane stacji z profilu „Dom”

#### Scenario: Niepoprawna moc
- **WHEN** użytkownik wpisuje w New QSO moc „-5” albo „QRP” i próbuje zapisać QSO
- **THEN** program odmawia zapisu i wskazuje pole mocy

#### Scenario: Moc przy operacjach na profilu
- **GIVEN** QSO z mocą 5 W w profilu „Dom”
- **WHEN** użytkownik przywraca dane z profilu „Dom” albo usuwa ten profil z zachowaniem QSO
- **THEN** QSO nadal ma moc 5 W

### Requirement: Moc i sprzęt z WSJT-X
Przy zapisie z `LoggedADIF` program SHALL zapisać poprawne `TX_PWR` jako moc QSO, z profilem i bez niego. `MY_RIG`, `MY_ANTENNA`, `MY_LAT`, `MY_LON` i `MY_ALTITUDE` MUST trafić do pól dodatkowych QSO.

#### Scenario: Moc i radio w rekordzie
- **GIVEN** aktywny Profil QSO „Dom”
- **WHEN** WSJT-X przesyła `LoggedADIF` z `TX_PWR` 50 i `MY_RIG` IC7300
- **THEN** QSO ma moc 50 W i pole dodatkowe `MY_RIG` IC7300, a Dziennik nie ma ostrzeżenia o różnicy od profilu

## REMOVED Requirements

### Requirement: Cofnięcie nadpisania w pojedynczym QSO
**Reason**: W QSO z profilem wszystkie pola własnej stacji są tylko do odczytu, a moc nie jest dziedziczona, więc nie ma nadpisania, które można cofnąć pojedynczo.
**Migration**: Wyjątek z importu ADIF usuwa wybór innego Profilu QSO w Edycji QSO albo przywrócenie danych z Profilu QSO. Moc usuwa się przez wyczyszczenie pola.
