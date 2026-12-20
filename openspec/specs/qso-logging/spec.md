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
- **WHEN** użytkownik otwiera to QSO w oknie Edycja QSO
- **THEN** program pokazuje lokator jako nadpisany, a znak stacji jako pusty z podpowiedzią wartości dziedziczonej z profilu

#### Scenario: Wyróżnienie nadpisań na liście QSO
- **GIVEN** QSO z nadpisanym lokatorem i dziedziczonym znakiem stacji
- **WHEN** użytkownik ogląda to QSO w oknie Log
- **THEN** lista pokazuje wartości efektywne obu pól i wyróżnia lokator jako nadpisany

### Requirement: Cofnięcie nadpisania w pojedynczym QSO
Program SHALL pozwalać usunąć nadpisanie wybranego pola w pojedynczym QSO, tak że pole znów dziedziczy wartość z Profilu QSO.

#### Scenario: Powrót do wartości z profilu
- **GIVEN** QSO z lokatorem nadpisanym na KN09ac i Profil QSO z lokatorem KN09ab
- **WHEN** użytkownik usuwa nadpisanie lokatora w tym QSO
- **THEN** QSO ma lokator KN09ab dziedziczony z profilu

### Requirement: Lokator korespondenta
QSO SHALL móc zawierać lokator korespondenta (odpowiednik pola `GRIDSQUARE` w ADIF). Pole MAY być puste. Wartość niepusta MUST być lokatorem Maidenhead o długości 2, 4, 6 albo 8 znaków i MUST być zapisywana wielkimi literami.

#### Scenario: Zapis lokatora korespondenta
- **WHEN** użytkownik zapisuje QSO z lokatorem korespondenta jo90ab
- **THEN** QSO ma lokator korespondenta JO90AB

#### Scenario: Niepoprawny lokator
- **WHEN** użytkownik próbuje zapisać QSO z lokatorem korespondenta JO9
- **THEN** program odmawia zapisu i wskazuje pole lokatora korespondenta

### Requirement: Edycja zapisanego QSO
Program SHALL pozwalać zmienić w zapisanym QSO wszystkie pola łączności, między innymi znak korespondenta, datę i czas UTC, częstotliwość, pasmo, emisję, raporty RST, lokator korespondenta i referencje korespondenta. Zmieniane QSO MUST spełniać te same reguły co nowe QSO. Edycja MUST NOT zmieniać operatora ani powiązania z Profilem QSO.

#### Scenario: Poprawka znaku
- **GIVEN** zapisane QSO ze znakiem DL1ABD
- **WHEN** użytkownik zmienia znak na DL1ABC i zapisuje QSO
- **THEN** QSO ma znak DL1ABC, a jego operator i Profil QSO są bez zmian

#### Scenario: Usunięcie wymaganego pola
- **GIVEN** zapisane QSO
- **WHEN** użytkownik czyści emisję i próbuje zapisać QSO
- **THEN** program odmawia zapisu, a QSO pozostaje bez zmian

#### Scenario: Dopisanie referencji SOTA
- **GIVEN** zapisane QSO z OK1ABC/P bez referencji korespondenta
- **WHEN** użytkownik wpisuje w Edycji QSO referencję SOTA korespondenta OK/KR-001 i zapisuje QSO
- **THEN** QSO ma referencję SOTA korespondenta OK/KR-001

### Requirement: Referencje korespondenta
QSO SHALL móc zawierać referencje programów dyplomowych stacji korespondenta: SOTA, POTA, WWFF i IOTA. Pola są opcjonalne. Program MUST zapisywać referencje wielkimi literami i MUST odrzucić referencję w niepoprawnym formacie, wskazując pole.

#### Scenario: Łączność z aktywatorem SOTA
- **WHEN** użytkownik zapisuje QSO z OK1ABC/P z referencją SOTA korespondenta „ok/kr-001”
- **THEN** QSO ma referencję SOTA korespondenta OK/KR-001

#### Scenario: Niepoprawna referencja
- **WHEN** użytkownik wpisuje referencję SOTA korespondenta „OKKR001” i próbuje zapisać QSO
- **THEN** program odmawia zapisu i wskazuje pole referencji SOTA

### Requirement: Dodatkowe pola ADIF w QSO
QSO SHALL móc zawierać dodatkowe pola ADIF, których program nie obsługuje albo których wartości nie dało się przyjąć przy imporcie, z nazwami i wartościami takimi jak w pliku. Pola dodatkowe MUST NOT być edytowalne w programie, a Edycja QSO MUST je zachowywać bez zmian.

#### Scenario: Edycja QSO z polami dodatkowymi
- **GIVEN** zaimportowane QSO z polem dodatkowym `NAME` Hans
- **WHEN** użytkownik zmienia w Edycji QSO raport odebrany i zapisuje QSO
- **THEN** QSO nadal ma pole dodatkowe `NAME` Hans

#### Scenario: Niepoprawny lokator z pliku
- **GIVEN** plik z rekordem, którego `GRIDSQUARE` ma wartość JO9
- **WHEN** użytkownik importuje plik
- **THEN** QSO nie ma lokatora korespondenta, a wartość JO9 jest zachowana jako pole dodatkowe `GRIDSQUARE`

### Requirement: Wymiana w zawodach
QSO SHALL móc zawierać nadaną i odebraną wymianę jako dowolny tekst (na przykład numer, strefę, lokator albo skrót województwa). Pola są opcjonalne. QSO zapisane w układzie Contest MUST mieć nadaną wymianę z pola nadawanej wymiany i odebraną z pola odebranej wymiany.

#### Scenario: Zapis wymiany
- **GIVEN** układ Contest, nadawana wymiana KN09
- **WHEN** użytkownik zapisuje QSO z DL1ABC z odebraną wymianą JO62
- **THEN** QSO ma nadaną wymianę KN09 i odebraną JO62

### Requirement: Pola zawodów w QSO
QSO zapisane w trybie Contest SHALL przechowywać wymianę w polach zgodnych z ADIF: raport RST w RST nadanym i odebranym, numer łączności w `STX` i `SRX` jako liczby, a pozostałe pola wymiany w `STX_STRING` i `SRX_STRING` (kilka pól rozdzielonych spacją, w kolejności z definicji). Wartość pola wskazującego pole ADIF (`CQZ`, `ITUZ`, `STATE`) MUST trafiać także do tego pola.

#### Scenario: CQ WW
- **GIVEN** tryb Contest w CQ WW DX CW, własna strefa 15 i profil z identyfikatorem CQ-WW-CW
- **WHEN** użytkownik zapisuje QSO z JA1ABC z RST odebranym 599 i strefą 25
- **THEN** QSO ma RST nadany i odebrany 599, `STX_STRING` 15, `SRX_STRING` 25, `CQZ` 25 i `CONTEST_ID` CQ-WW-CW

#### Scenario: Numer łączności
- **GIVEN** tryb Contest w SP DX dla stacji spoza Polski, następny numer 7
- **WHEN** użytkownik zapisuje QSO z SP9ABC z RST odebranym 599 i województwem K
- **THEN** QSO ma `STX` 7, pusty `STX_STRING` i `SRX_STRING` K

#### Scenario: Zapis kodu funkcyjnego IARU HF
- **GIVEN** tryb Contest w IARU HF i odebrana wymiana R1
- **WHEN** operator zapisuje QSO
- **THEN** QSO ma `SRX_STRING` R1, a kod R1 nie jest zapisywany jako strefa `ITUZ` z wymiany

### Requirement: Edycja pól zawodów
Edycja QSO SHALL pozwalać zmienić numer nadany i odebrany oraz tekst wymiany nadanej i odebranej. Numer MUST być liczbą całkowitą dodatnią albo pusty. Zmiana tekstu wymiany MUST NOT zmieniać `CQZ`, `ITUZ` i `STATE`, które edytuje się osobno.

#### Scenario: Poprawka numeru odebranego
- **GIVEN** QSO z `SRX` 123
- **WHEN** użytkownik zmienia w Edycji QSO numer odebrany na 132 i zapisuje
- **THEN** QSO ma `SRX` 132

#### Scenario: Numer niebędący liczbą
- **WHEN** użytkownik wpisuje w Edycji QSO numer odebrany 12A
- **THEN** program nie zapisuje QSO i wskazuje błędne pole

### Requirement: Usunięcie pojedynczego QSO
Edycja QSO SHALL pozwalać usunąć otwartą łączność po potwierdzeniu. Program MUST odświeżyć Log, Last QSO oraz stan zaliczeń profilu. W aktywnych zawodach MUST przeliczyć również numerację i mnożniki.

#### Scenario: Potwierdzenie usunięcia QSO
- **GIVEN** operator otworzył Edycję QSO dla błędnie zapisanej łączności
- **WHEN** wybiera „Usuń QSO” i potwierdza
- **THEN** program usuwa tylko tę łączność i zamyka jej edycję

#### Scenario: Anulowanie usunięcia QSO
- **WHEN** operator anuluje potwierdzenie usunięcia
- **THEN** QSO pozostaje w logu, a okno edycji pozostaje otwarte

### Requirement: Zapis QSO z LoggedADIF
OxiLog SHALL zapisać poprawny rekord z `LoggedADIF` w logu otwartym przy przyjęciu komunikatu, z czasem z ADIF i z profilem aktywnym w tej chwili albo `NULL`. Pole stacji z ADIF równe wartości profilu MUST pozostać w QSO puste i dziedziczone. Pole różne od profilu, nieobecne w profilu albo zapisane bez profilu MUST być wartością QSO.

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

### Requirement: Ochrona zapisu przed powtórzeniem komunikatu
Program MUST zapisać co najwyżej jedno QSO po retransmisji tego samego rekordu `LoggedADIF` w danym logu. Program MUST odrzucić rekord z niepoprawnymi danymi wymaganymi do zapisu oraz poinformować, gdy w chwili przyjęcia komunikatu log jest zamknięty.

#### Scenario: Ponownie odebrany rekord
- **GIVEN** to samo QSO z `LoggedADIF` zapisano wcześniej
- **WHEN** WSJT-X ponownie wysyła ten rekord
- **THEN** liczba QSO w logu się nie zwiększa

#### Scenario: Brak otwartego logu
- **WHEN** OxiLog odbiera `LoggedADIF` przy zamkniętym logu
- **THEN** pokazuje informację o braku logu, a późniejsze otwarcie logu nie zapisuje tego QSO

### Requirement: Ostrzeżenie o nadpisaniu profilu przez WSJT-X
Gdy QSO zapisane z `LoggedADIF` z powiązanym Profilem QSO ma nadpisane pola stacji, program SHALL zapisać ostrzeżenie w dzienniku programu na poziomie WARN. Ostrzeżenie MUST podawać znak korespondenta, czas QSO, nazwę profilu oraz każde nadpisane pole z wartością z WSJT-X i wartością profilu.

#### Scenario: Lokator różny od profilu
- **GIVEN** aktywny Profil QSO „Dom” z lokatorem JO90
- **WHEN** WSJT-X przesyła `LoggedADIF` dla JA1ABC z `MY_GRIDSQUARE` JO90AB
- **THEN** program zapisuje QSO i wypisuje ostrzeżenie WARN z JA1ABC, czasem QSO, profilem „Dom” i polem `MY_GRIDSQUARE` z wartościami JO90AB i JO90

#### Scenario: Dane zgodne albo brak profilu
- **WHEN** QSO z WSJT-X nie ma nadpisanych pól stacji albo nie ma powiązanego profilu
- **THEN** program nie wypisuje ostrzeżenia

### Requirement: Imię i QTH korespondenta
QSO SHALL móc zawierać imię korespondenta (odpowiednik pola `NAME` w ADIF) i jego QTH (odpowiednik `QTH`) jako dowolny tekst. Pola są opcjonalne. Program MUST usuwać spacje z początku i końca wartości. Edycja QSO SHALL pozwalać zmienić oba pola.

#### Scenario: Poprawka imienia
- **GIVEN** zapisane QSO z imieniem „Jon”
- **WHEN** użytkownik zmienia w Edycji QSO imię na „John” i zapisuje QSO
- **THEN** QSO ma imię „John”, a Log pokazuje nową wartość
