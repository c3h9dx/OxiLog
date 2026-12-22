# Spec Delta

## MODIFIED Requirements

### Requirement: Nadpisanie danych stacji w pojedynczym QSO
Przy powiązanym profilu New QSO i Edycja QSO MUST pokazywać tylko do odczytu pola własnej stacji: STATION_CALLSIGN, CONTEST_ID, MY_GRIDSQUARE, MY_VUCC_GRIDS, MY_CITY, MY_DXCC, MY_CQ_ZONE, MY_ITU_ZONE, MY_STATE, MY_CNTY, MY_SOTA_REF, MY_POTA_REF, MY_WWFF_REF i MY_IOTA. Pozostałe pola stacji MAY być nadpisane. Ręczny zapis MUST zachować istniejące wyjątki importu. W QSO bez profilu pola własnej stacji pozostają edytowalne.

#### Scenario: Nadpisanie lokatora
- **GIVEN** aktywny Profil QSO z lokatorem KN09ab
- **WHEN** użytkownik otwiera dane stacji w New QSO lub Edycji QSO
- **THEN** własny lokator KN09ab jest tylko do odczytu, a lokator korespondenta pozostaje edytowalny

#### Scenario: Nadpisanie mocy
- **GIVEN** aktywny Profil QSO z mocą 100 W
- **WHEN** użytkownik zapisuje QSO z mocą 10 W
- **THEN** QSO ma moc 10 W, a kolejne QSO bez zmiany mocy mają moc 100 W z profilu

#### Scenario: Własne lokatory graniczne z profilu
- **GIVEN** aktywny Profil QSO z lokatorami granicznymi KN09,KN19
- **WHEN** użytkownik zapisuje QSO w New QSO i otwiera je w Edycji QSO
- **THEN** QSO ma własne lokatory graniczne KN09,KN19 dziedziczone z profilu, pokazane tylko do odczytu

#### Scenario: Własne lokatory graniczne w QSO bez profilu
- **GIVEN** QSO bez powiązanego profilu
- **WHEN** użytkownik wpisuje w Edycji QSO własne lokatory graniczne KN09,KN29 i zapisuje
- **THEN** zapis jest zablokowany, a Edycja QSO pokazuje błąd listy granicznej

### Requirement: Zapis QSO z LoggedADIF
OxiLog SHALL zapisać poprawne LoggedADIF z czasem ADIF w logu i z profilem aktywnymi w chwili odbioru. Przy profilu 14 chronionych pól MUST dziedziczyć jego wartości, również puste. Pozostałe obecne pola stacji różne od profilu zapisuje się jako nadpisania. Bez profilu program MUST zapisać dane stacji z rekordu i puste powiązanie.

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

## ADDED Requirements

### Requirement: Dane odbioru i lokatory graniczne w Edycji QSO
Edycja QSO SHALL pozwalać ustawić, zmienić i wyczyścić pasmo odbioru (`BAND_RX`), częstotliwość odbioru (`FREQ_RX`, w kHz) i lokatory graniczne korespondenta (`VUCC_GRIDS`). Zapis zmienionego pola MUST usunąć zachowaną w polach dodatkowych niepoprawną wartość tego samego pola ADIF. Zmiana tych pól MUST NOT oznaczać QSO jako zmienionego po wysłaniu do Club Log.

#### Scenario: Lokatory graniczne z karty
- **GIVEN** QSO na 2M z lokatorem JO90
- **WHEN** operator wpisuje w Edycji QSO lokatory graniczne „jo90, jo91”, zaznacza otrzymaną kartę QSL i zapisuje
- **THEN** w VUCC na 144 MHz potwierdzone są JO90 i JO91, a eksport ADIF zawiera `VUCC_GRIDS` JO90,JO91

#### Scenario: Inne pasmo odbioru
- **GIVEN** QSO na 2M zaliczone w VUCC, bez propagacji
- **WHEN** operator ustawia w Edycji QSO pasmo odbioru 70CM i zapisuje
- **THEN** QSO nie liczy się w VUCC

#### Scenario: Niepoprawna lista z importu
- **GIVEN** QSO z zachowanym polem dodatkowym `VUCC_GRIDS` JO90,JO92
- **WHEN** operator wpisuje lokatory graniczne JO90,JO91 i zapisuje
- **THEN** QSO ma lokatory graniczne JO90,JO91 i nie ma pola dodatkowego `VUCC_GRIDS`, a inne pola dodatkowe są bez zmian

#### Scenario: Zmiana po wysłaniu do Club Log
- **GIVEN** QSO wysłane do Club Log
- **WHEN** operator zmienia tylko pasmo odbioru i zapisuje
- **THEN** stan Club Log pozostaje „wysłane”

### Requirement: Poprawność danych odbioru i lokatorów granicznych
New QSO i Edycja QSO MUST odmówić zapisu i wskazać pole, gdy pasmo odbioru jest nieznane, częstotliwość odbioru leży w innym paśmie niż podane pasmo odbioru, lista graniczna nie składa się z dwóch pól o wspólnej krawędzi albo czterech o wspólnym narożniku lub nie zawiera pola lokatora korespondenta. Sama częstotliwość odbioru bez pasma MUST być dozwolona.

#### Scenario: Niesąsiadujące pola
- **WHEN** operator wpisuje lokatory graniczne JO90,JO92 i zapisuje
- **THEN** zapis jest zablokowany, a program wskazuje błąd listy granicznej

#### Scenario: Lista bez lokatora korespondenta
- **GIVEN** lokator korespondenta JO80AB
- **WHEN** operator wpisuje lokatory graniczne JO90,JO91 i zapisuje
- **THEN** zapis jest zablokowany, a program podaje, że lista nie zawiera lokatora korespondenta

#### Scenario: Częstotliwość odbioru spoza pasma
- **WHEN** operator ustawia pasmo odbioru 70CM i częstotliwość odbioru 145950 kHz i zapisuje
- **THEN** zapis jest zablokowany, a program wskazuje błąd częstotliwości odbioru
