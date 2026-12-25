# qso-logging Specification

## Purpose

Określa, jak program zapisuje łączności (QSO) oraz jak dane stacji w QSO wynikają z Profilu QSO, z możliwością nadpisania ich w pojedynczej łączności.

## Requirements

### Requirement: Zapis QSO
Program SHALL zapisywać QSO zawierające co najmniej znak korespondenta, datę i czas w UTC, pasmo lub częstotliwość, emisję oraz raporty RST nadany i odebrany. Znak korespondenta, data i czas, pasmo lub częstotliwość oraz emisja MUST być wypełnione. Nowe QSO SHALL dostać czas podany przez operatora, a bez niego czas UTC chwili zapisu.

#### Scenario: Zapis kompletnego QSO
- **WHEN** użytkownik bez podawania czasu wpisuje znak DL1ABC, częstotliwość 14.025 MHz, emisję CW, RST 599/579 i zapisuje QSO
- **THEN** program zapisuje QSO z tymi danymi i czasem UTC chwili zapisu

#### Scenario: Brak znaku korespondenta
- **WHEN** użytkownik próbuje zapisać QSO bez znaku korespondenta
- **THEN** program odmawia zapisu i wskazuje brakujące pole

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

### Requirement: Lokator korespondenta
QSO SHALL móc zawierać lokator korespondenta (odpowiednik pola `GRIDSQUARE` w ADIF). Pole MAY być puste. Wartość niepusta MUST być lokatorem Maidenhead o długości 2, 4, 6 albo 8 znaków i MUST być zapisywana wielkimi literami.

#### Scenario: Zapis lokatora korespondenta
- **WHEN** użytkownik zapisuje QSO z lokatorem korespondenta jo90ab
- **THEN** QSO ma lokator korespondenta JO90AB

#### Scenario: Niepoprawny lokator
- **WHEN** użytkownik próbuje zapisać QSO z lokatorem korespondenta JO9
- **THEN** program odmawia zapisu i wskazuje pole lokatora korespondenta

### Requirement: Edycja zapisanego QSO
Program SHALL pozwalać zmienić w zapisanym QSO wszystkie pola łączności, między innymi znak korespondenta, datę i czas UTC, częstotliwość, pasmo, emisję, raporty RST, lokator korespondenta i referencje korespondenta. Zmieniane QSO MUST spełniać te same reguły co nowe QSO. Edycja MUST NOT zmieniać operatora. Powiązanie z Profilem QSO MUST zmieniać się tylko wtedy, gdy użytkownik wybierze inny profil.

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
QSO zapisane w trybie Contest SHALL przechowywać wymianę w polach zgodnych z ADIF: raport RST w RST nadanym i odebranym, numer łączności w `STX` i `SRX` jako liczby, a pozostałe pola wymiany w `STX_STRING` i `SRX_STRING` (kilka pól rozdzielonych spacją, w kolejności z definicji). Wartość pola wskazującego pole ADIF (`CQZ`, `ITUZ`, `STATE`, `GRIDSQUARE`, `CNTY`) MUST trafiać także do tego pola.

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

#### Scenario: Odebrany lokator
- **GIVEN** tryb Contest w zawodach z numerem i lokatorem w wymianie, pasmo 2M
- **WHEN** operator zapisuje QSO z DL1ABC z odebraną grupą „015 JO62QM”
- **THEN** QSO ma `SRX` 15, `SRX_STRING` JO62QM i lokator korespondenta JO62QM, a w VUCC na 144 MHz JO62 jest zrobiony

#### Scenario: Lokator wpisany przed wejściem w zawody
- **GIVEN** w New QSO w trybie Standard wpisano lokator JO90, a potem włączono zawody z lokatorem w wymianie
- **WHEN** operator zapisuje QSO z odebranym lokatorem JO62QM
- **THEN** QSO ma lokator korespondenta JO62QM

#### Scenario: Odebrany kod gminy
- **GIVEN** tryb Contest w PGA-TEST
- **WHEN** operator zapisuje QSO z SP8OOB z odebraną grupą `001KS01`
- **THEN** QSO ma `SRX` 1, `SRX_STRING` KS01 i `CNTY` KS01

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
Po zapisie program SHALL zgłosić WARN dla jawnej różnicy między danymi stacji WSJT-X a profilem. Wpis MUST podać znak korespondenta, czas, profil, pola i obie wartości: zachowaną z profilu i pominiętą z rekordu. Moc nie jest daną profilu i MUST NOT powodować ostrzeżenia. Przykład treści: `WSJT-X station data differs from profile …; kept profile MY_GRIDSQUARE=JO90 (received JO90AB)`.

#### Scenario: Lokator różny od profilu
- **GIVEN** aktywny Profil QSO „Dom” z lokatorem JO90
- **WHEN** WSJT-X przesyła `LoggedADIF` dla JA1ABC z `MY_GRIDSQUARE` JO90AB
- **THEN** program zapisuje QSO i wypisuje ostrzeżenie WARN z JA1ABC, czasem QSO, profilem „Dom” i polem `MY_GRIDSQUARE` z wartościami JO90AB i JO90

#### Scenario: Dane zgodne albo brak profilu
- **WHEN** QSO z WSJT-X nie zawiera wartości różniących się od profilu albo nie ma powiązanego profilu
- **THEN** program nie wypisuje ostrzeżenia

### Requirement: Imię i QTH korespondenta
QSO SHALL móc zawierać imię korespondenta (odpowiednik pola `NAME` w ADIF) i jego QTH (odpowiednik `QTH`) jako dowolny tekst. Pola są opcjonalne. Program MUST usuwać spacje z początku i końca wartości. Edycja QSO SHALL pozwalać zmienić oba pola.

#### Scenario: Poprawka imienia
- **GIVEN** zapisane QSO z imieniem „Jon”
- **WHEN** użytkownik zmienia w Edycji QSO imię na „John” i zapisuje QSO
- **THEN** QSO ma imię „John”, a Log pokazuje nową wartość

### Requirement: Pogoda kosmiczna w QSO
QSO SHALL móc zawierać SFI (liczba całkowita 0–300), indeks K (0–9) i indeks A (0–400), odpowiedniki pól ADIF `SFI`, `K_INDEX` i `A_INDEX`. Edycja QSO bez zmiany czasu MUST zachować te wartości.

#### Scenario: Edycja innego pola
- **GIVEN** zapisane QSO z SFI 145, K 3 i A 6
- **WHEN** użytkownik zmienia w Edycji QSO imię korespondenta i zapisuje QSO
- **THEN** QSO nadal ma SFI 145, K 3 i A 6

### Requirement: Dopisywanie pogody kosmicznej przy zapisie
Przy zapisie w New QSO i z `LoggedADIF` program SHALL dopisać każdą z wartości SFI, K i A, która jest ważna w chwili QSO według wymagania „Ważność pogody kosmicznej”. Kp i SFI MUST być zaokrąglone do najbliższej liczby całkowitej. Wartość nieważna albo nieznana MUST zostać pusta. Wartość podana w rekordzie `LoggedADIF` MUST mieć pierwszeństwo.

#### Scenario: Zapis z ważnymi wartościami
- **GIVEN** ważne Kp 2,67, Ap 6 i SFI 145,4
- **WHEN** operator zapisuje QSO z DL1ABC w New QSO
- **THEN** QSO ma SFI 145, K 3 i A 6

#### Scenario: QSO z czasem z przeszłości
- **GIVEN** ważne tylko wartości z dzisiejszego dnia
- **WHEN** WSJT-X przesyła `LoggedADIF` z QSO sprzed trzech dni
- **THEN** QSO nie ma SFI, K ani A

#### Scenario: WSJT-X z własnym SFI
- **GIVEN** ważne K, A i SFI 145
- **WHEN** WSJT-X przesyła `LoggedADIF` z polem `SFI` 150
- **THEN** QSO ma SFI 150 z rekordu oraz K i A dopisane przez program

### Requirement: Komentarz do QSO
QSO SHALL móc zawierać komentarz (odpowiednik pola `COMMENT` w ADIF) jako dowolny tekst w jednym wierszu. Pole jest opcjonalne. Program MUST zastępować znaki nowego wiersza spacją i usuwać spacje z początku i końca wartości, a pusta wartość MUST oznaczać brak komentarza. Edycja QSO SHALL pozwalać zmienić komentarz.

#### Scenario: Poprawka komentarza
- **GIVEN** zapisane QSO z komentarzem „PSE QSL direct”
- **WHEN** użytkownik zmienia w Edycji QSO komentarz na „tnx” i zapisuje QSO
- **THEN** QSO ma komentarz „tnx”

#### Scenario: Usunięcie komentarza
- **GIVEN** zapisane QSO z komentarzem „tnx”
- **WHEN** użytkownik czyści w Edycji QSO pole komentarza i zapisuje QSO
- **THEN** QSO nie ma komentarza

### Requirement: Hrabstwo korespondenta
QSO SHALL mieć pole hrabstwa korespondenta (ADIF `CNTY`), domyślnie puste. Edycja QSO MUST pozwalać je wpisać, zmienić i wyczyścić; wartość zapisuje się bez spacji na początku i końcu, a pusta oznacza brak hrabstwa.

#### Scenario: Wpisanie hrabstwa
- **GIVEN** zapisane QSO z W1AW bez hrabstwa
- **WHEN** użytkownik wpisuje w Edycji QSO hrabstwo „CT,Hartford ” i zapisuje QSO
- **THEN** QSO ma hrabstwo CT,Hartford

#### Scenario: Wyczyszczenie hrabstwa
- **GIVEN** zapisane QSO z hrabstwem CT,HARTFORD
- **WHEN** użytkownik czyści w Edycji QSO hrabstwo i zapisuje QSO
- **THEN** QSO nie ma hrabstwa

### Requirement: Propagacja i satelita w QSO
QSO SHALL móc zawierać propagację (ADIF `PROP_MODE`, kod z wyliczenia ADIF) i nazwę satelity (ADIF `SAT_NAME`, tekst bez spacji na początku i końcu). Oba pola są domyślnie puste. Edycja QSO MUST pozwalać wybrać propagację z listy oraz wpisać, zmienić i wyczyścić nazwę satelity.

#### Scenario: Oznaczenie łączności satelitarnej
- **GIVEN** zapisane QSO na 2M z lokatorem JO90, bez propagacji
- **WHEN** użytkownik ustawia w Edycji QSO propagację SAT i satelitę „RS-44 ” i zapisuje QSO
- **THEN** QSO ma propagację SAT i satelitę RS-44, a w VUCC liczy się w Satellite zamiast na 144 MHz

#### Scenario: Wyczyszczenie propagacji
- **GIVEN** zapisane QSO z propagacją ES
- **WHEN** użytkownik wybiera w Edycji QSO pustą propagację i zapisuje QSO
- **THEN** QSO nie ma propagacji, a eksport ADIF nie zawiera `PROP_MODE`

#### Scenario: Niepoprawna propagacja z importu
- **GIVEN** QSO z zachowanym polem dodatkowym `PROP_MODE` XYZ
- **WHEN** użytkownik ustawia w Edycji QSO propagację SAT i zapisuje QSO
- **THEN** QSO ma propagację SAT i nie ma pola dodatkowego `PROP_MODE`

### Requirement: Wybór Profilu QSO w Edycji QSO
Edycja QSO SHALL mieć listę wszystkich Profili QSO logu, także zablokowanych, z zaznaczonym profilem tego QSO. QSO bez profilu MUST nie mieć zaznaczenia i MAY dostać profil. Lista MUST NOT pozwalać na odpięcie QSO od profilu. Po wyborze innego profilu formularz MUST od razu pokazać dane stacji dziedziczone z tego profilu, a QSO MUST zmienić się dopiero po zapisaniu. Profil i pola łączności MUST zapisać się razem albo wcale.

#### Scenario: Przeniesienie QSO do innego profilu
- **GIVEN** QSO w profilu „Dom” z lokatorem JO90 i profil „Wakacje” z lokatorem JO82
- **WHEN** użytkownik wybiera w Edycji QSO profil „Wakacje” i zapisuje QSO
- **THEN** QSO jest w profilu „Wakacje” z lokatorem stacji JO82, a operator i pola łączności są bez zmian

#### Scenario: Podgląd przed zapisem
- **GIVEN** otwarta Edycja QSO z profilu „Dom”
- **WHEN** użytkownik wybiera profil „Wakacje” z lokatorem JO82 i anuluje edycję
- **THEN** formularz przed anulowaniem pokazywał lokator stacji JO82, a QSO pozostaje w profilu „Dom”

#### Scenario: QSO bez profilu
- **GIVEN** QSO bez profilu, z własnym znakiem stacji SP9OLD
- **WHEN** użytkownik wybiera w Edycji QSO profil „Dom” ze znakiem SP9ABC i zapisuje QSO
- **THEN** QSO jest w profilu „Dom” i ma znak stacji SP9ABC

#### Scenario: Błąd w polu łączności
- **WHEN** użytkownik wybiera inny profil, czyści emisję i próbuje zapisać QSO
- **THEN** program odmawia zapisu, a QSO pozostaje w dotychczasowym profilu

#### Scenario: QSO z aktywnych zawodów
- **GIVEN** aktywny tryb Contest z profilem, w którym jest jedno QSO
- **WHEN** użytkownik przenosi to QSO do profilu spoza zawodów
- **THEN** okno Contest pokazuje zero QSO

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

### Requirement: Pogoda kosmiczna po zmianie czasu QSO
Po zmianie czasu w Edycji QSO program SHALL dla każdej z wartości SFI, K i A osobno zapisać wartość ważną w nowym czasie. Gdy takiej nie ma, a czas zmienił się w dowolną stronę o więcej niż okres odświeżania tej wartości (K: 3 h, A i SFI: 24 h), program MUST ją usunąć z QSO. Przy mniejszej albo równej zmianie MUST zostawić dotychczasową.

#### Scenario: Ważne wartości dla nowego czasu
- **GIVEN** QSO z SFI 100, K 1 i A 2 oraz SFI 145, K 3 i A 6 ważne w nowym czasie
- **WHEN** użytkownik zmienia czas QSO w Edycji QSO i zapisuje
- **THEN** QSO ma SFI 145, K 3 i A 6

#### Scenario: Mała poprawka starego QSO
- **GIVEN** QSO sprzed miesiąca z SFI 100, K 1 i A 2, bez ważnych wartości dla jego czasu
- **WHEN** użytkownik przesuwa czas QSO o 3 godziny
- **THEN** QSO nadal ma SFI 100, K 1 i A 2

#### Scenario: Zmiana większa niż okres K
- **GIVEN** to samo QSO
- **WHEN** użytkownik przesuwa czas QSO wstecz o 5 godzin
- **THEN** QSO ma SFI 100 i A 2, a nie ma K

#### Scenario: Zmiana większa niż doba
- **GIVEN** to samo QSO
- **WHEN** użytkownik przesuwa czas QSO o dwa dni
- **THEN** QSO nie ma SFI, K ani A

### Requirement: Wpis o zmianie pogody kosmicznej w Dzienniku
Gdy zmiana czasu w Edycji QSO zmieniła SFI, K albo A, program SHALL dodać wpis INFO ze znakiem, nowym czasem oraz starą i nową wartością zmienionych pól pod nazwami ADIF, np. `Space weather of QSO with DL1ABC updated for new time 2026-11-20T18:45:00Z: SFI 100 -> 145, K_INDEX 1 -> none`. Bez zmiany wartości wpis MUST NOT powstać.

#### Scenario: Usunięte K w Dzienniku
- **GIVEN** QSO z DL1ABC z SFI 100, K 1 i A 2, bez ważnych wartości dla jego czasu
- **WHEN** użytkownik przesuwa czas QSO na 2026-11-20 18:45 UTC, o 5 godzin
- **THEN** Dziennik ma wpis INFO `Space weather of QSO with DL1ABC updated for new time 2026-11-20T18:45:00Z: K_INDEX 1 -> none`

#### Scenario: Zachowane wartości w Dzienniku
- **WHEN** użytkownik przesuwa czas starego QSO o godzinę, a SFI, K i A zostają
- **THEN** Dziennik nie ma wpisu o zmianie pogody kosmicznej

### Requirement: Pogoda kosmiczna przy ręcznym czasie
Przy zapisie z ręcznym czasem program SHALL dopisać tylko te wartości SFI, K i A, które są ważne w podanym czasie według wymagania „Ważność pogody kosmicznej”. Pozostałe MUST być puste.

#### Scenario: QSO sprzed kilku dni
- **GIVEN** ważne SFI, K i A tylko z dzisiejszego dnia
- **WHEN** operator zapisuje w New QSO łączność z ręcznym czasem sprzed trzech dni
- **THEN** QSO nie ma SFI, K ani A

#### Scenario: Część wartości ważna
- **GIVEN** czas, w którym znane A i SFI są ważne, a znane K nie
- **WHEN** operator zapisuje QSO z tym czasem
- **THEN** QSO ma A i SFI, a nie ma K

### Requirement: Wpis o ręcznym czasie w Dzienniku
Udany zapis nowego QSO z ręcznym czasem SHALL dodać wpis INFO `QSO with DL1ABC saved with manual time 2026-12-20T18:45:00Z`, ze znakiem i czasem tego QSO. Zapis odrzucony z powodu czasu MUST dodać wpis ERROR z przyczyną.

#### Scenario: Zapis z ręcznym czasem w Dzienniku
- **WHEN** operator zapisuje QSO z DL1ABC z ręcznym czasem 2026-12-20 18:45
- **THEN** Dziennik ma wpis INFO `QSO with DL1ABC saved with manual time 2026-12-20T18:45:00Z`

#### Scenario: Zapis z czasem bieżącym w Dzienniku
- **WHEN** operator zapisuje QSO przy włączonym „Czas teraz”
- **THEN** Dziennik nie ma wpisu o ręcznym czasie

#### Scenario: Odrzucony czas w Dzienniku
- **WHEN** operator próbuje zapisać QSO z czasem z przyszłości
- **THEN** Dziennik ma wpis ERROR z przyczyną
