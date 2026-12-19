# Delta specyfikacji

## MODIFIED Requirements

### Requirement: Zapis QSO z LoggedADIF
HLog SHALL zapisać poprawny rekord z `LoggedADIF` w logu otwartym przy przyjęciu komunikatu, z czasem z ADIF i z profilem aktywnym w tej chwili albo `NULL`. Pole stacji z ADIF równe wartości profilu MUST pozostać w QSO puste i dziedziczone. Pole różne od profilu, nieobecne w profilu albo zapisane bez profilu MUST być wartością QSO.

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
- **THEN** QSO ma nadpisany tylko lokator JO90AB, a znak stacji dziedziczy z profilu

#### Scenario: Zapis bez aktywnego profilu
- **GIVEN** otwarty log bez aktywnego profilu
- **WHEN** WSJT-X przesyła poprawne `LoggedADIF` z własnym znakiem i lokatorem
- **THEN** QSO otrzymuje `profile_id = NULL` i zachowuje znak stacji oraz lokator z ADIF

## ADDED Requirements

### Requirement: Ostrzeżenie o nadpisaniu profilu przez WSJT-X
Gdy QSO zapisane z `LoggedADIF` z powiązanym Profilem QSO ma nadpisane pola stacji, program SHALL zapisać ostrzeżenie w dzienniku programu na poziomie WARN. Ostrzeżenie MUST podawać znak korespondenta, czas QSO, nazwę profilu oraz każde nadpisane pole z wartością z WSJT-X i wartością profilu.

#### Scenario: Lokator różny od profilu
- **GIVEN** aktywny Profil QSO „Dom” z lokatorem JO90
- **WHEN** WSJT-X przesyła `LoggedADIF` dla JA1ABC z `MY_GRIDSQUARE` JO90AB
- **THEN** program zapisuje QSO i wypisuje ostrzeżenie WARN z JA1ABC, czasem QSO, profilem „Dom” i polem `MY_GRIDSQUARE` z wartościami JO90AB i JO90

#### Scenario: Dane zgodne albo brak profilu
- **WHEN** QSO z WSJT-X nie ma nadpisanych pól stacji albo nie ma powiązanego profilu
- **THEN** program nie wypisuje ostrzeżenia
