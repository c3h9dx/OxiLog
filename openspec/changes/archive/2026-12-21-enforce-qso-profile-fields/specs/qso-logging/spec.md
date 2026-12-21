## MODIFIED Requirements

### Requirement: Nadpisanie danych stacji w pojedynczym QSO
Przy powiązanym profilu New QSO i Edycja QSO MUST pokazywać tylko do odczytu pola własnej stacji: STATION_CALLSIGN, CONTEST_ID, MY_GRIDSQUARE, MY_CITY, MY_DXCC, MY_CQ_ZONE, MY_ITU_ZONE, MY_STATE, MY_CNTY, MY_SOTA_REF, MY_POTA_REF, MY_WWFF_REF i MY_IOTA. Pozostałe pola stacji MAY być nadpisane. Ręczny zapis MUST zachować istniejące wyjątki importu. W QSO bez profilu pola własnej stacji pozostają edytowalne.

#### Scenario: Nadpisanie lokatora
- **GIVEN** aktywny Profil QSO z lokatorem KN09ab
- **WHEN** użytkownik otwiera dane stacji w New QSO lub Edycji QSO
- **THEN** własny lokator KN09ab jest tylko do odczytu, a lokator korespondenta pozostaje edytowalny

#### Scenario: Nadpisanie mocy
- **GIVEN** aktywny Profil QSO z mocą 100 W
- **WHEN** użytkownik zapisuje QSO z mocą 10 W
- **THEN** QSO ma moc 10 W, a kolejne QSO bez zmiany mocy mają moc 100 W z profilu

### Requirement: Wartość efektywna pola
Wartością efektywną SHALL być nadpisanie QSO, a przy jego braku wartość profilu. Program MUST odróżniać pochodzenie wartości także dla chronionych pól tylko do odczytu.

#### Scenario: Rozróżnienie pól w podglądzie QSO
- **GIVEN** QSO z nadpisanym lokatorem i dziedziczonym znakiem stacji
- **WHEN** użytkownik otwiera to QSO w oknie Edycja QSO
- **THEN** program pokazuje lokator z importu jako nadpisany i znak stacji jako dziedziczony, oba tylko do odczytu

#### Scenario: Wyróżnienie nadpisań na liście QSO
- **GIVEN** QSO z nadpisanym lokatorem i dziedziczonym znakiem stacji
- **WHEN** użytkownik ogląda to QSO w oknie Log
- **THEN** lista pokazuje wartości efektywne obu pól i wyróżnia lokator jako nadpisany

### Requirement: Cofnięcie nadpisania w pojedynczym QSO
Program SHALL umożliwiać cofnięcie nadpisania pojedynczego edytowalnego pola. W powiązanym QSO indywidualna edycja MUST zachować także chronione nadpisanie po imporcie do wskazanego profilu.

#### Scenario: Powrót do wartości z profilu
- **GIVEN** QSO z mocą nadpisaną na 5 W i Profil QSO z mocą 50 W
- **WHEN** użytkownik usuwa nadpisanie mocy w tym QSO
- **THEN** QSO ma moc 50 W dziedziczoną z profilu

### Requirement: Zapis QSO z LoggedADIF
OxiLog SHALL zapisać poprawne LoggedADIF z czasem ADIF w logu i z profilem aktywnymi w chwili odbioru. Przy profilu 13 chronionych pól MUST dziedziczyć jego wartości, również puste. Pozostałe obecne pola stacji różne od profilu zapisuje się jako nadpisania. Bez profilu program MUST zapisać dane stacji z rekordu i puste powiązanie.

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
Po zapisie program SHALL zgłosić WARN dla jawnej różnicy między danymi stacji WSJT-X a profilem. Wpis MUST podać znak korespondenta, czas, profil, pola i obie wartości oraz rozróżnić pominięte dane chronione od zastosowanych nadpisań. Przykład treści: `WSJT-X station data differs from profile …; kept profile MY_GRIDSQUARE=JO90 (received JO90AB)`.

#### Scenario: Lokator różny od profilu
- **GIVEN** aktywny Profil QSO „Dom” z lokatorem JO90
- **WHEN** WSJT-X przesyła `LoggedADIF` dla JA1ABC z `MY_GRIDSQUARE` JO90AB
- **THEN** program zapisuje QSO i wypisuje ostrzeżenie WARN z JA1ABC, czasem QSO, profilem „Dom” i polem `MY_GRIDSQUARE` z wartościami JO90AB i JO90

#### Scenario: Dane zgodne albo brak profilu
- **WHEN** QSO z WSJT-X nie zawiera wartości różniących się od profilu albo nie ma powiązanego profilu
- **THEN** program nie wypisuje ostrzeżenia
