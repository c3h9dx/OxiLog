# adif-exchange Specification

## Purpose

Określa wymianę logu w formacie ADIF (`.adi`): polecenia importu i eksportu w menu Log, odwzorowanie pól ADIF na pola QSO, pomijanie duplikatów, raport importu i zakres eksportu.

## Requirements

### Requirement: Polecenia ADIF w menu Log
Menu Log SHALL zawierać polecenia „Importuj ADIF…” i „Eksportuj ADIF…”, także w natywnym menu macOS. Polecenia MUST być niedostępne, gdy żaden log nie jest otwarty.

#### Scenario: Brak otwartego logu
- **GIVEN** program bez otwartego logu
- **WHEN** użytkownik otwiera menu Log
- **THEN** polecenia „Importuj ADIF…” i „Eksportuj ADIF…” są nieaktywne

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

### Requirement: Odwzorowanie pól ADIF
Import SHALL przyjmować pola QSO: znak, czas, częstotliwość (FREQ w MHz), pasmo, emisję, raporty, lokator korespondenta, referencje SOTA, POTA, WWFF i IOTA, operatora, dane stacji, potwierdzenia oraz stany wysłania do LoTW, eQSL i Club Log. Brakujące pasmo MUST wynikać z częstotliwości. Emisję MUST wyznaczać niepuste SUBMODE lub, gdy go brak, MODE. Import MUST zachować USB, LSB i ogólne SSB.

#### Scenario: Emisja z SUBMODE
- **WHEN** użytkownik importuje rekord z `MODE` MFSK i `SUBMODE` FT4
- **THEN** QSO ma emisję FT4

#### Scenario: Pasmo z częstotliwości
- **WHEN** użytkownik importuje rekord z `FREQ` 7.0125 bez pola `BAND`
- **THEN** QSO ma częstotliwość 7012,5 kHz i pasmo 40M

#### Scenario: Stan wysłania z pliku
- **WHEN** użytkownik importuje rekord z `LOTW_QSL_SENT` Y, `LOTW_QSLSDATE` 20261201 i `CLUBLOG_QSO_UPLOAD_STATUS` N
- **THEN** QSO ma stan LoTW „wysłane” z datą 2026-12-01, stan Club Log „nie wysyłać” i stan eQSL „do wysłania”, a raport importu nie wymienia tych pól jako dodatkowych

### Requirement: Rekordy odrzucane
Rekord bez znaku, daty i czasu, emisji albo bez pasma i częstotliwości SHALL być pomijany, a raport importu MUST podawać numer rekordu i powód.

#### Scenario: Rekord bez emisji
- **GIVEN** plik z trzema rekordami, z których drugi nie ma pola `MODE`
- **WHEN** użytkownik importuje plik
- **THEN** w logu są dwa nowe QSO, a raport wskazuje rekord 2 z powodem „brak emisji”

### Requirement: Pomijanie duplikatów
Import SHALL pomijać rekord, gdy w logu albo wcześniej w tym samym pliku jest QSO z tym samym znakiem, pasmem, emisją i czasem co do sekundy. Gdy rekord ma `TIME_ON` bez sekund, MUST wystarczyć ta sama data, godzina i minuta; tak samo, gdy sekund nie ma wcześniejszy rekord pliku. Raport importu MUST podawać liczbę pominiętych duplikatów.

#### Scenario: Ponowny import tego samego pliku
- **GIVEN** plik zaimportowany już do logu
- **WHEN** użytkownik importuje ten sam plik ponownie
- **THEN** log nie dostaje nowych QSO, a raport podaje, że wszystkie rekordy są duplikatami

#### Scenario: Dwa bliskie QSO w pliku
- **GIVEN** plik z dwoma rekordami z DL1ABC na 20M w CW, z `TIME_ON` 123000 i 123300
- **WHEN** użytkownik importuje plik do pustego logu
- **THEN** log ma oba QSO, a raport podaje 0 duplikatów

#### Scenario: Bliskie QSO w logu
- **GIVEN** log z QSO z DL1ABC na 20M w CW o 12:30:00
- **WHEN** użytkownik importuje rekord z tym samym znakiem, pasmem i emisją z `TIME_ON` 123001
- **THEN** log ma oba QSO

#### Scenario: Rekord bez sekund
- **GIVEN** log z QSO z DL1ABC na 20M w CW o 18:30:42
- **WHEN** użytkownik importuje dwa rekordy z tym samym znakiem, pasmem i emisją, z `TIME_ON` 1830 i 1831
- **THEN** pierwszy rekord jest duplikatem, a drugi zostaje dodany

#### Scenario: Rekord bez sekund wcześniej w pliku
- **GIVEN** plik z dwoma rekordami z DL1ABC na 20M w CW, najpierw z `TIME_ON` 1830, potem 183042
- **WHEN** użytkownik importuje plik do pustego logu
- **THEN** log ma jedno QSO, a drugi rekord jest duplikatem pierwszego

#### Scenario: Potwierdzenie z innym czasem
- **GIVEN** log z QSO z DL1ABC na 20M w CW o 12:30:00
- **WHEN** użytkownik importuje potwierdzenia eQSL z rekordem tej łączności z `TIME_ON` 1240
- **THEN** QSO dostaje potwierdzenie eQSL, bo reguła duplikatów nie dotyczy importu potwierdzeń

### Requirement: Raport importu
Po imporcie program SHALL pokazać raport: liczbę zaimportowanych QSO, duplikatów i rekordów odrzuconych oraz nazwy pól zachowanych jako dodatkowe z liczbą wystąpień. Pojedynczych duplikatów i rekordów odrzuconych raport MUST NOT wymieniać: są problematycznymi wpisami. Import MUST być wykonany w całości albo wcale: błąd zapisu w trakcie MUST zostawić log bez QSO z tego importu.

#### Scenario: Pola dodatkowe w raporcie
- **GIVEN** plik, którego rekordy mają pola `NOTES` i `MY_RIG`
- **WHEN** użytkownik importuje plik
- **THEN** raport wymienia `NOTES` i `MY_RIG` jako pola zachowane w QSO

#### Scenario: Liczby bez listy wpisów
- **WHEN** import odrzuca 2 rekordy i pomija 48 duplikatów
- **THEN** raport podaje 2 odrzucone i 48 duplikatów, bez znaków i numerów tych rekordów

### Requirement: Eksport do pliku ADIF
Eksport SHALL zapisywać do wybranego pliku `.adi` QSO z wybranego zakresu: cały log albo QSO widoczne w oknie Log po bieżących filtrach. Każdy rekord MUST zawierać znak, datę i czas UTC, pasmo, emisję (z `SUBMODE` tam, gdzie ADIF go wymaga), częstotliwość, raporty, lokator i referencje korespondenta, operatora, wartości efektywne pól stacji oraz pola dodatkowe QSO. Nagłówek pliku MUST podawać wersję ADIF i nazwę programu.

#### Scenario: Eksport po filtrze
- **GIVEN** log z QSO na 20M i 40M, okno Log z filtrem pasma 40M
- **WHEN** użytkownik eksportuje QSO widoczne w oknie Log
- **THEN** plik zawiera tylko QSO z 40M

#### Scenario: FT4 w eksporcie
- **GIVEN** QSO w emisji FT4
- **WHEN** użytkownik eksportuje log
- **THEN** rekord ma `MODE` MFSK i `SUBMODE` FT4

### Requirement: Wymiana bez utraty danych
Eksport logu, do którego zaimportowano plik ADIF, SHALL zawierać wszystkie pola tego pliku z pierwotnymi wartościami poza `COUNTRY`, `APP_OXILOG_PROFILE_NAME`, stanami N karty QSL, LoTW i eQSL oraz nieznanym `BAND` zastąpionym pasmem z `FREQ`. Częstotliwość, pasmo, emisja i czas MUST mieć to samo znaczenie w zapisie kanonicznym ADIF, a stan odbioru V MUST być zapisany jako Y. Czas `TIME_ON` MUST być zapisywany zawsze z sekundami (`HHMMSS`), także gdy w pliku miał postać `HHMM`.

#### Scenario: Import i eksport
- **GIVEN** plik z rekordem zawierającym `NAME` Hans i `COMMENT` tnx QSO
- **WHEN** użytkownik importuje plik do pustego logu i eksportuje cały log
- **THEN** rekord w nowym pliku ma `NAME` Hans i `COMMENT` tnx QSO

#### Scenario: Czas z sekundami w eksporcie
- **GIVEN** plik z rekordem z `TIME_ON` 1830
- **WHEN** użytkownik importuje plik i eksportuje log
- **THEN** rekord w nowym pliku ma `TIME_ON` 183000

#### Scenario: Domyślne stany karty
- **GIVEN** plik z rekordem z `QSL_SENT` N i `QSL_RCVD` N
- **WHEN** użytkownik importuje plik i eksportuje log
- **THEN** rekord w nowym pliku nie ma pól `QSL_SENT` i `QSL_RCVD`, a raport importu nie wymienia ich jako dodatkowych

#### Scenario: Domyślne stany serwisów
- **GIVEN** plik z rekordem z `LOTW_QSL_SENT` N, `LOTW_QSL_RCVD` N, `EQSL_QSL_SENT` N i `EQSL_QSL_RCVD` N
- **WHEN** użytkownik importuje plik i eksportuje log
- **THEN** rekord w nowym pliku nie ma tych pól, a raport importu nie wymienia ich jako dodatkowych

### Requirement: Imię i QTH w ADIF
Import SHALL przyjmować `NAME` i `QTH` jako pola QSO, a eksport MUST zapisywać je z wartości QSO, gdy nie są puste. Pola te MUST NOT być wymieniane w raporcie importu jako pola dodatkowe.

#### Scenario: Import imienia
- **WHEN** użytkownik importuje rekord z `NAME` Hans i `QTH` Berlin
- **THEN** QSO ma imię „Hans” i QTH „Berlin”, a raport importu nie wymienia `NAME` ani `QTH` jako pól dodatkowych

#### Scenario: Eksport imienia
- **GIVEN** QSO z imieniem „Hans” i bez QTH
- **WHEN** użytkownik eksportuje log
- **THEN** rekord ma `NAME` Hans i nie ma pola `QTH`

### Requirement: Stany wysłania w ADIF
Stany wysłania SHALL odpowiadać polom ADIF. `LOTW_QSL_SENT` i `EQSL_QSL_SENT`: Y to „wysłane”, I to „nie wysyłać”, a N, R, Q albo brak pola to „do wysłania”. `CLUBLOG_QSO_UPLOAD_STATUS`: Y to „wysłane”, N to „nie wysyłać”, M to „zmienione po wysłaniu”, a brak pola to „do wysłania”. Daty wysłania SHALL odpowiadać polom `LOTW_QSLSDATE`, `EQSL_QSLSDATE` i `CLUBLOG_QSO_UPLOAD_DATE`.

#### Scenario: Oczekujące wysłanie w pliku
- **WHEN** użytkownik importuje rekord z `EQSL_QSL_SENT` R
- **THEN** QSO ma stan eQSL „do wysłania”

#### Scenario: Niepoprawny stan wysłania
- **WHEN** użytkownik importuje rekord z `LOTW_QSL_SENT` X
- **THEN** QSO ma stan LoTW „do wysłania”, a `LOTW_QSL_SENT` X jest zachowane jako pole dodatkowe i wymienione w raporcie importu

### Requirement: Eksport stanów wysłania
Eksport SHALL zapisywać stan wysłania każdego serwisu w polach ADIF ze stanów wysłania: „wysłane” z datą wysłania, „nie wysyłać” i „zmienione po wysłaniu”. Stan „do wysłania” MUST być zapisany wartością R albo Q z importowanego pliku, a gdy QSO jej nie ma, bez pola stanu.

#### Scenario: Eksport wysłanego QSO
- **GIVEN** QSO ze stanem LoTW „wysłane” z datą 2026-12-01 i stanem Club Log „do wysłania” bez wartości z pliku
- **WHEN** użytkownik eksportuje log
- **THEN** rekord ma `LOTW_QSL_SENT` Y i `LOTW_QSLSDATE` 20261201 i nie ma pola `CLUBLOG_QSO_UPLOAD_STATUS`

#### Scenario: Zachowanie wartości z pliku
- **GIVEN** zaimportowany rekord z `LOTW_QSL_SENT` Q
- **WHEN** użytkownik eksportuje log
- **THEN** rekord ma `LOTW_QSL_SENT` Q

### Requirement: Dopasowanie profilu w trybie Auto
Auto SHALL dopasować osobno dla każdego przyjmowanego QSO profil w otwartym logu według dokładnej zgodności wszystkich 16 pól własnej stacji z wymagania „Nadpisanie danych stacji w pojedynczym QSO”. Gdy rekord ma `APP_OXILOG_PROFILE_NAME`, profil MUST mieć też tę samą nazwę. Brak pola stacji MUST być porównywany jak pusta wartość. Gdy nie ma dopasowania, program MUST utworzyć profil z tym zestawem i używać go ponownie dla tego samego zestawu. Moc i pola dodatkowe nie uczestniczą w porównaniu.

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

### Requirement: Brak znaku stacji w Auto odrzuca cały plik
Przed przyjęciem pliku Auto MUST sprawdzić STATION_CALLSIGN we wszystkich rekordach, również pomijanych później jako duplikaty. Brak lub pusty znak w dowolnym rekordzie MUST odrzucić cały import z informacją o polu, liczbie takich rekordów i numerze pierwszego z nich. Odmowa i błąd zapisu MUST pozostawić liczbę QSO i profili bez zmian.

#### Scenario: Ostatni rekord bez znaku stacji
- **GIVEN** pierwszy rekord wymaga nowego profilu, a ostatni zawiera CALL i OPERATOR, lecz nie STATION_CALLSIGN
- **WHEN** operator rozpoczyna Auto
- **THEN** program zgłasza brak STATION_CALLSIGN w ostatnim rekordzie, zapisuje błąd ERROR i nie zapisuje żadnego profilu ani QSO

#### Scenario: Kilka rekordów bez znaku stacji
- **GIVEN** plik ze 100 rekordami, w którym rekord 17 nie ma STATION_CALLSIGN, a rekord 40 ma to pole puste
- **WHEN** operator rozpoczyna Auto
- **THEN** okno i wpis ERROR w Dzienniku podają 2 rekordy bez STATION_CALLSIGN i numer 17, a okno ma przycisk „Pokaż problematyczne (2)”

#### Scenario: Ponowienie ze wskazaniem profilu
- **WHEN** operator ponawia import tego samego poprawnego poza brakiem STATION_CALLSIGN pliku, wskazując profil
- **THEN** import przyjmuje rekordy zgodnie ze zwykłymi regułami walidacji i duplikatów, a brakujący znak stacji pochodzi ze wskazanego profilu

### Requirement: Wstęga SSB w eksporcie ADIF
Eksport USB, LSB i SSB SHALL zapisywać MODE=SSB. Dla USB i LSB MUST podawać zapisaną wstęgę w SUBMODE. Dla ogólnego SSB MUST pomijać SUBMODE.

#### Scenario: USB na 40 m i LSB na 20 m
- **WHEN** operator importuje SSB/USB na 7,1 MHz i SSB/LSB na 14,2 MHz, a następnie eksportuje oba QSO
- **THEN** log przechowuje odpowiednio USB i LSB, a eksport zachowuje obie wejściowe pary MODE i SUBMODE

#### Scenario: Ogólne SSB
- **WHEN** operator importuje MODE=SSB na 7,1 MHz bez SUBMODE i eksportuje zapisane QSO
- **THEN** log zawiera SSB, a rekord wyjściowy zawiera MODE=SSB bez SUBMODE

#### Scenario: Dziennik wymiany ADIF
- **WHEN** poprawnie kończy się import lub eksport rekordów z USB, LSB albo ogólnym SSB
- **THEN** zwykłe podsumowanie operacji trafia do Dziennika jako INFO, a brak wstęgi przy SSB nie powoduje ostrzeżenia

### Requirement: Pogoda kosmiczna w ADIF
Import SHALL zapisywać poprawne `SFI`, `K_INDEX` i `A_INDEX` w polach QSO, a wartość spoza zakresu ADIF albo nieczytelną MUST zachować jako pole dodatkowe. Import MUST NOT dopisywać wartości, których nie ma w pliku. Eksport MUST zapisywać te pola, gdy QSO je ma.

#### Scenario: Import i eksport
- **WHEN** operator importuje rekord z `SFI` 145, `K_INDEX` 3 i `A_INDEX` 12, a potem eksportuje log
- **THEN** QSO ma te wartości w swoich polach, raport nie wymienia ich jako dodatkowych, a rekord wyjściowy zawiera `SFI` 145, `K_INDEX` 3 i `A_INDEX` 12

#### Scenario: Wartość spoza zakresu
- **WHEN** operator importuje rekord z `K_INDEX` 12
- **THEN** QSO nie ma indeksu K, a `K_INDEX` 12 zostaje polem dodatkowym i wraca przy eksporcie

#### Scenario: Import bez pogody kosmicznej
- **GIVEN** ważne bieżące K, A i SFI
- **WHEN** operator importuje rekord bez tych pól
- **THEN** zaimportowane QSO nie ma SFI, K ani A

### Requirement: Komentarz w ADIF
Import SHALL przyjmować `COMMENT` jako komentarz QSO, a eksport MUST zapisywać `COMMENT` z komentarza QSO, gdy nie jest pusty. `COMMENT` MUST NOT być wymieniany w raporcie importu jako pole dodatkowe ani zapisywany w polach dodatkowych QSO.

#### Scenario: Import komentarza
- **WHEN** użytkownik importuje rekord z `COMMENT` „PSE QSL direct”
- **THEN** QSO ma komentarz „PSE QSL direct”, a raport importu nie wymienia `COMMENT` jako pola dodatkowego

#### Scenario: Eksport komentarza
- **GIVEN** QSO z komentarzem „tnx” wpisanym w Edycji QSO
- **WHEN** użytkownik eksportuje log
- **THEN** rekord ma jedno pole `COMMENT` z wartością tnx

### Requirement: Pole COUNTRY w ADIF
Import pliku ADIF i zapis QSO z rekordu ADIF od WSJT-X SHALL pomijać pole `COUNTRY`, także powtórzone w rekordzie: MUST NOT zapisywać go w QSO ani w polach dodatkowych i MUST NOT wymieniać go w raporcie importu. `COUNTRY` MUST NOT wpływać na DXCC QSO. Eksport MUST NOT zapisywać pola `COUNTRY`; kraj korespondenta podaje pole `DXCC`, także dla numeru spoza listy krajów.

#### Scenario: Import i eksport rekordu z COUNTRY
- **GIVEN** plik z rekordem z `DXCC` 230 i `COUNTRY` GERMANY
- **WHEN** użytkownik importuje plik do pustego logu i eksportuje cały log
- **THEN** raport importu nie wymienia `COUNTRY`, a rekord w nowym pliku ma `DXCC` 230 i nie ma pola `COUNTRY`

#### Scenario: Rekord tylko z COUNTRY
- **WHEN** użytkownik importuje rekord z DL1ABC z `COUNTRY` GERMANY i bez pola `DXCC`
- **THEN** QSO nie ma numeru DXCC, a polecenie przeliczenia DXCC uzupełnia go ze znaku

#### Scenario: Kraj skreślony w eksporcie
- **GIVEN** QSO z DXCC 81, którego nie ma na liście krajów
- **WHEN** użytkownik eksportuje log
- **THEN** rekord ma `DXCC` 81 i nie ma pola `COUNTRY`

### Requirement: Hrabstwo korespondenta w ADIF
Import SHALL przyjmować `CNTY` jako hrabstwo korespondenta w QSO, a eksport MUST zapisywać `CNTY` z wartości QSO, gdy nie jest pusta. Pole `CNTY` MUST NOT być wymieniane w raporcie importu jako pole dodatkowe.

#### Scenario: Import hrabstwa
- **WHEN** użytkownik importuje rekord z `CNTY` CT,HARTFORD
- **THEN** QSO ma hrabstwo CT,HARTFORD, a raport importu nie wymienia `CNTY` jako pola dodatkowego

#### Scenario: Eksport hrabstwa
- **GIVEN** QSO z hrabstwem CT,HARTFORD i drugie QSO bez hrabstwa
- **WHEN** użytkownik eksportuje log
- **THEN** pierwszy rekord ma `CNTY` CT,HARTFORD, a drugi nie ma pola `CNTY`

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

### Requirement: Nazwa profilu tworzonego w trybie Auto
Profil tworzony przez Auto dla rekordu z `APP_OXILOG_PROFILE_NAME` SHALL dostać tę nazwę. Dla rekordu bez tego pola: profil dla QSO z `CONTEST_ID` SHALL dostać nazwę zawodów z jedynej wczytanej definicji o tym identyfikatorze, bez rozróżniania wielkości liter. Gdy takiej definicji nie ma albo jest ich kilka, nazwą MUST być sam identyfikator. Profil dla QSO bez `CONTEST_ID` MUST dostać nazwę ze znaku stacji i lokatora.

#### Scenario: Zawody ze znaną definicją
- **GIVEN** wczytana definicja „CQ WW DX CW” z identyfikatorem CQ-WW-CW i log bez profili
- **WHEN** użytkownik importuje w Auto QSO z `CONTEST_ID` cq-ww-cw
- **THEN** powstaje profil „CQ WW DX CW” z identyfikatorem CQ-WW-CW

#### Scenario: Zawody bez definicji
- **GIVEN** żadna wczytana definicja nie ma identyfikatora SAC-CW
- **WHEN** użytkownik importuje w Auto QSO z `CONTEST_ID` SAC-CW
- **THEN** powstaje profil „SAC-CW”

#### Scenario: QSO spoza zawodów
- **WHEN** użytkownik importuje w Auto QSO bez `CONTEST_ID`, ze znakiem SP9ABC i lokatorem JO90
- **THEN** nowy profil ma nazwę „SP9ABC JO90”

### Requirement: Zajęta nazwa profilu w trybie Auto
Gdy nazwa zawodów jest zajęta, Auto SHALL dopisać do niej znak stacji i lokator. Gdy zajęta jest nazwa ze znakiem i lokatorem, program MUST dopisać kolejny wolny numer od 2. Import MUST NOT zmieniać nazw istniejących profili.

#### Scenario: Te same zawody z innego miejsca
- **GIVEN** log z profilem „CQ WW DX CW”
- **WHEN** użytkownik importuje w Auto QSO z tych zawodów ze znakiem SP9ABC/P i lokatorem JO91, które nie pasują do tego profilu
- **THEN** powstaje profil „CQ WW DX CW SP9ABC/P JO91”

#### Scenario: Zajęta także nazwa ze znakiem i lokatorem
- **GIVEN** log z profilami „CQ WW DX CW” i „CQ WW DX CW SP9ABC JO90”
- **WHEN** Auto tworzy kolejny profil tych zawodów dla znaku SP9ABC i lokatora JO90
- **THEN** profil ma nazwę „CQ WW DX CW SP9ABC JO90 2”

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

### Requirement: Lista pominiętych duplikatów
Problematyczne wpisy importu ADIF SHALL obejmować rekordy odrzucone, a po nich pominięte duplikaty, w każdej grupie w kolejności z pliku. Komentarz duplikatu MUST podawać numer rekordu, znak, pasmo, emisję i czas UTC z pliku oraz czas QSO z logu albo numer wcześniejszego rekordu pliku, z którym rekord się powtarza. Pole tekstowe okna MAY pokazać tylko pierwsze 500 wpisów i MUST wtedy podać liczbę pozostałych.

#### Scenario: Duplikat QSO z logu
- **GIVEN** log z QSO z DL1ABC na 20M w CW 2026-12-20 18:30:42
- **WHEN** użytkownik importuje plik, którego rekord 2 to ta sama łączność z `TIME_ON` 1830
- **THEN** komentarz podaje rekord 2 z DL1ABC, 20M, CW i czasem z pliku oraz QSO z logu z czasem 2026-12-20 18:30:42, a rekord ma nadal `TIME_ON` 1830

#### Scenario: Duplikat w pliku
- **GIVEN** plik, którego rekord 3 powtarza rekord 1
- **WHEN** użytkownik importuje plik do pustego logu
- **THEN** komentarz podaje rekord 3 jako powtórzenie rekordu 1

#### Scenario: Duża liczba duplikatów
- **GIVEN** log z zaimportowanym plikiem z 1200 QSO
- **WHEN** użytkownik importuje ten plik ponownie i otwiera problematyczne wpisy
- **THEN** raport podaje 1200 duplikatów, a pole pokazuje pierwsze 500 wpisów i informację o 700 kolejnych

#### Scenario: Odrzucony rekord za duplikatami
- **GIVEN** plik, którego rekordy 1–600 są duplikatami, a rekord 601 nie ma emisji
- **WHEN** użytkownik importuje plik i otwiera problematyczne wpisy
- **THEN** pierwszym wpisem jest rekord 601

### Requirement: Podsumowanie importu ADIF w Dzienniku
Udany import pliku ADIF SHALL dodać do Dziennika jeden wpis INFO z trybem importu, liczbą zaimportowanych QSO, pominiętych duplikatów i utworzonych profili. Pojedyncze duplikaty MUST NOT mieć własnych wpisów.

#### Scenario: Import z duplikatami
- **WHEN** import Auto dodaje 2 QSO, pomija 3 duplikaty i tworzy jeden profil
- **THEN** Dziennik ma wpis INFO `ADIF import completed: mode=auto, imported=2, duplicates=3, profiles_created=1` i żadnego wpisu o pojedynczym duplikacie

### Requirement: Nazwa Profilu QSO w eksporcie ADIF
Eksport ADIF SHALL zapisywać w każdym rekordzie QSO z profilem pole `APP_OXILOG_PROFILE_NAME` z nazwą tego profilu. QSO bez profilu MUST NOT mieć tego pola. Pole MUST NOT trafiać do wysyłki do LoTW, eQSL ani Club Log.

#### Scenario: Eksport QSO z profilem i bez profilu
- **GIVEN** log z QSO w profilu „Góry Świętokrzyskie” i QSO bez profilu
- **WHEN** użytkownik eksportuje cały log
- **THEN** pierwszy rekord ma `APP_OXILOG_PROFILE_NAME` Góry Świętokrzyskie, a drugi nie ma tego pola

#### Scenario: Wysyłka do serwisu
- **GIVEN** QSO w profilu „Dom” do wysłania do LoTW, eQSL i Club Log
- **WHEN** program przygotowuje dane do wysłania
- **THEN** żaden z rekordów nie zawiera nazwy profilu

### Requirement: Nazwa Profilu QSO w imporcie Auto
Import Auto SHALL odtworzyć profile o nazwach z `APP_OXILOG_PROFILE_NAME`, także gdy mają te same dane stacji. Nazwę MUST porównywać z uwzględnieniem wielkości liter, bez spacji na początku i końcu, a pustą traktować jak brak pola. Nowy profil MUST dostać nazwę z pliku bez zmian, także gdy profil o tej nazwie i innych danych już istnieje. Istniejące profile MUST NOT się zmienić.

#### Scenario: Zawody z dwóch lat
- **GIVEN** plik z QSO z profili „SP DX 2025” i „SP DX 2026” o tych samych danych stacji
- **WHEN** użytkownik importuje plik w Auto do logu bez profili
- **THEN** powstają profile „SP DX 2025” i „SP DX 2026”, a każde QSO jest w swoim profilu

#### Scenario: Istniejący profil o tej samej nazwie i danych
- **GIVEN** log z profilem „Dom” i plik z nowym QSO z nazwą Dom i tymi samymi danymi stacji
- **WHEN** użytkownik importuje plik w Auto
- **THEN** QSO trafia do istniejącego profilu i nie powstaje żaden profil

#### Scenario: Te same dane pod inną nazwą
- **GIVEN** log z profilem „Domyślny” i plik z nowym QSO z nazwą Dom i tymi samymi danymi stacji
- **WHEN** użytkownik importuje plik w Auto
- **THEN** powstaje profil „Dom”, a „Domyślny” się nie zmienia

#### Scenario: Ta sama nazwa i inne dane
- **GIVEN** log z profilem „Dom” z lokatorem JO82 i plik z dwoma nowymi QSO z nazwą Dom i lokatorem JO90
- **WHEN** użytkownik importuje plik w Auto
- **THEN** powstaje jeden profil „Dom” z lokatorem JO90 dla obu QSO, a wcześniejszy ma nadal JO82

#### Scenario: Rekord bez nazwy
- **GIVEN** log z profilem „Dom” i plik z innego programu z nowym QSO o tych samych danych stacji
- **WHEN** użytkownik importuje plik w Auto
- **THEN** QSO trafia do profilu „Dom”

### Requirement: Nazwa profilu z pliku poza trybem Auto
Przy imporcie do wskazanego profilu program SHALL pominąć `APP_OXILOG_PROFILE_NAME`. W żadnym trybie pole MUST NOT zostać polem dodatkowym QSO ani być wymienione w raporcie importu.

#### Scenario: Wskazany profil
- **GIVEN** plik z QSO z nazwą SP DX 2025
- **WHEN** użytkownik importuje go do wskazanego profilu „Dom” i eksportuje log
- **THEN** QSO jest w profilu „Dom”, raport nie wymienia tego pola, a rekord w nowym pliku ma `APP_OXILOG_PROFILE_NAME` Dom

### Requirement: Okno problematycznych wpisów
Gdy import ma problematyczne wpisy, czyli takie, których dane nie trafiły do logu, podsumowanie SHALL mieć przycisk „Pokaż problematyczne (N)” z ich liczbą. Przycisk otwiera okno z tymi wpisami w polu tekstowym, w którym można zaznaczać tekst, ale MUST NOT dać się go zmienić. Bez problematycznych wpisów przycisku MUST NOT być. Zamknięcie okna, także klawiszem Esc, wraca do podsumowania.

#### Scenario: Otwarcie okna
- **GIVEN** podsumowanie importu z 2 rekordami odrzuconymi i 48 duplikatami
- **WHEN** użytkownik naciska „Pokaż problematyczne (50)”
- **THEN** otwiera się okno z 50 wpisami

#### Scenario: Import bez problemów
- **WHEN** wszystkie rekordy pliku trafiają do logu, a jeden ma pole zachowane jako dodatkowe
- **THEN** podsumowanie nie ma przycisku „Pokaż problematyczne”

#### Scenario: Powrót do podsumowania
- **GIVEN** otwarte okno problematycznych wpisów
- **WHEN** użytkownik naciska Esc
- **THEN** zamyka się tylko to okno, a podsumowanie jest nadal widoczne

#### Scenario: Próba zmiany tekstu
- **GIVEN** kursor w polu tekstowym okna
- **WHEN** użytkownik pisze, wkleja albo naciska Delete
- **THEN** tekst się nie zmienia

### Requirement: Tekst problematycznych wpisów
Tekst problematycznych wpisów SHALL być poprawnym plikiem ADIF z nagłówkiem. Każdy rekord MUST mieć wszystkie odczytane pola z pierwotnymi wartościami, a bezpośrednio przed nim MUST być komentarz w języku interfejsu z przyczyną problemu. Komentarz MUST NOT zawierać znaku `<`, także z danych rekordu.

#### Scenario: Rekord odrzucony
- **WHEN** rekord 17 pliku z DL1ABC na 20M nie ma emisji
- **THEN** przed rekordem jest komentarz z numerem 17 i przyczyną „brak emisji”, a rekord ma `<CALL:6>DL1ABC` i `<BAND:3>20M`

#### Scenario: Ponowny odczyt
- **GIVEN** zapisany tekst z 3 problematycznymi wpisami
- **WHEN** program odczytuje go jako plik ADIF
- **THEN** odczytuje 3 rekordy z tymi samymi polami i wartościami co w pliku źródłowym, bez tekstu komentarzy

#### Scenario: Znak specjalny w danych
- **GIVEN** odrzucony rekord, którego znak ma wartość `<EOR>`
- **WHEN** program tworzy tekst
- **THEN** komentarz nie zawiera `<`, a ponowny odczyt daje tę samą liczbę rekordów

### Requirement: Kopiowanie i zapis problematycznych wpisów
Okno SHALL mieć przyciski „Kopiuj” i „Zapisz .adi…”, które MUST obejmować wszystkie problematyczne wpisy. Wynik zapisu MUST trafić na pasek stanu i do Dziennika: udany jako INFO z liczbą wpisów i ścieżką, a nieudany jako ERROR ze ścieżką i przyczyną. Błąd MUST być widoczny także w oknie, a komunikat o udanym kopiowaniu albo zapisie MUST NOT się w nim pojawiać. Rezygnacja z wyboru pliku MUST NOT dodawać wpisu.

#### Scenario: Zapis do pliku
- **GIVEN** okno z 50 problematycznymi wpisami
- **WHEN** użytkownik zapisuje je do pliku
- **THEN** plik ma 50 rekordów z komentarzami, okno nie pokazuje potwierdzenia, a pasek stanu i Dziennik mają wpis INFO z liczbą 50 i ścieżką

#### Scenario: Nieudany zapis
- **WHEN** wybranego pliku nie można zapisać
- **THEN** okno pokazuje błąd i pozostaje otwarte, a Dziennik ma wpis ERROR ze ścieżką i przyczyną

#### Scenario: Kopiowanie
- **WHEN** użytkownik naciska „Kopiuj” w oknie z 1200 wpisami
- **THEN** schowek zawiera wszystkie 1200 wpisów z komentarzami

### Requirement: Własna karta QSL w imporcie ADIF
Import SHALL odczytywać stan własnej karty z `QSL_SENT`: N albo brak pola to „niewysłana”, R „poproszono o kartę”, Q „w kolejce do druku”, Y „wysłana”, I „nie wysyłać”, bez rozróżniania wielkości liter. `QSLSDATE` MUST być datą wysłania tylko przy Y. `QSL_SENT_VIA` B, D i E to droga, a `QSL_VIA` to manager. Inna wartość lub data przy innym stanie MUST zostać polem dodatkowym.

#### Scenario: Import wysłanej karty
- **WHEN** użytkownik importuje rekord z `QSL_SENT` Y, `QSLSDATE` 20261201, `QSL_SENT_VIA` B i `QSL_VIA` SP9ZZ
- **THEN** QSO ma kartę „wysłana” z datą 2026-12-01, drogę „biuro” i managera SP9ZZ, a raport importu nie wymienia tych pól jako dodatkowych

#### Scenario: Wysłana bez daty
- **WHEN** użytkownik importuje rekord z `QSL_SENT` Y bez `QSLSDATE`
- **THEN** QSO ma kartę „wysłana” bez daty

#### Scenario: Niepoprawny stan karty
- **WHEN** użytkownik importuje rekord z `QSL_SENT` X i `QSL_SENT_VIA` M
- **THEN** QSO ma kartę „niewysłana” bez drogi, a oba pola są zachowane jako dodatkowe i wymienione w raporcie importu

#### Scenario: Data przy karcie w kolejce
- **WHEN** użytkownik importuje rekord z `QSL_SENT` Q i `QSLSDATE` 20261201
- **THEN** QSO ma kartę „w kolejce do druku” bez daty, a `QSLSDATE` jest zachowane jako pole dodatkowe

### Requirement: Własna karta QSL w eksporcie ADIF
Eksport SHALL zapisywać stan własnej karty w `QSL_SENT`, datę wysłania w `QSLSDATE`, drogę w `QSL_SENT_VIA` i managera w `QSL_VIA`, gdy nie są puste. Stan „niewysłana” MUST być zapisany przez brak pola `QSL_SENT`. Wartość z pliku zastąpiona w Edycji QSO MUST NOT wrócić w eksporcie.

#### Scenario: Eksport wysłanej karty
- **GIVEN** QSO z kartą „wysłana” z datą 2026-12-01 i drogą „direct”, bez managera
- **WHEN** użytkownik eksportuje log
- **THEN** rekord ma `QSL_SENT` Y, `QSLSDATE` 20261201 i `QSL_SENT_VIA` D i nie ma pola `QSL_VIA`

#### Scenario: Stan poprawiony po imporcie
- **GIVEN** zaimportowane QSO z `QSL_SENT` X w polach dodatkowych
- **WHEN** użytkownik ustawia kartę „wysłana”, zapisuje QSO, potem ustawia „niewysłana”, zapisuje i eksportuje log
- **THEN** rekord nie ma pól `QSL_SENT` i `QSLSDATE`

### Requirement: DXCC 0 w ADIF
Import SHALL przyjmować `DXCC` 0 jako wartość QSO, a eksport MUST zapisywać `DXCC` 0 z wartości QSO. Raport importu MUST NOT wymieniać go jako pola dodatkowego. Rekord bez `DXCC` MUST dać QSO bez DXCC, a eksport takiego QSO MUST NOT zapisywać `DXCC`. `DXCC`, które nie jest liczbą od 0 do 999, MUST zostać polem dodatkowym.

#### Scenario: Stacja morska
- **WHEN** użytkownik importuje rekord z SV1KMK/MM z `DXCC` 0, a potem eksportuje log
- **THEN** QSO ma DXCC 0, raport nie wymienia `DXCC` jako pola dodatkowego, a rekord w nowym pliku ma jedno pole `DXCC` z wartością 0

#### Scenario: Rekord bez DXCC
- **WHEN** użytkownik importuje rekord bez `DXCC`, a potem eksportuje log
- **THEN** QSO nie ma DXCC, a rekord w nowym pliku nie ma pola `DXCC`

#### Scenario: Niepoprawna wartość
- **WHEN** użytkownik importuje rekord z `DXCC` 1000
- **THEN** QSO nie ma DXCC, a `DXCC` 1000 jest polem dodatkowym i raport je wymienia

#### Scenario: Nieznany kontynent przy DXCC 0
- **WHEN** użytkownik importuje rekord z `DXCC` 0 i `CONT` ??
- **THEN** QSO ma DXCC 0 bez kontynentu, a raport wymienia jako pole dodatkowe tylko `CONT`

### Requirement: Problematyczne wpisy po odmowie importu Auto
Gdy Auto odrzuca cały plik z powodu braku znaku stacji, komunikat o odmowie SHALL mieć przycisk „Pokaż problematyczne (N)”. Problematycznymi wpisami MUST być wtedy tylko rekordy bez znaku stacji, w kolejności z pliku, a komentarz każdego MUST podawać jego numer i brak STATION_CALLSIGN. Zamknięcie okna wpisów wraca do komunikatu. Przy innych błędach importu przycisku MUST NOT być.

#### Scenario: Rekordy bez znaku stacji
- **GIVEN** komunikat o odmowie importu Auto, w którym rekordy 17 i 40 nie mają znaku stacji, a rekord 50 nie ma emisji
- **WHEN** użytkownik naciska „Pokaż problematyczne (2)”
- **THEN** okno pokazuje rekordy 17 i 40 ze wszystkimi polami z pliku i komentarzami o braku STATION_CALLSIGN

#### Scenario: Powrót do komunikatu
- **GIVEN** okno problematycznych wpisów otwarte z komunikatu o odmowie
- **WHEN** użytkownik naciska Esc
- **THEN** zamyka się tylko to okno, a komunikat i przycisk są nadal widoczne

#### Scenario: Inny błąd importu
- **WHEN** import kończy się błędem zapisu do bazy albo plik nie jest plikiem ADIF
- **THEN** okno pokazuje błąd bez przycisku „Pokaż problematyczne”

### Requirement: Nieznane pasmo w imporcie ADIF
Gdy `BAND` nie jest pasmem ADIF, import SHALL przyjąć pasmo z `FREQ`, a wartość `BAND` MUST zachować jako pole dodatkowe. Gdy `FREQ` leży poza pasmami ADIF, QSO MUST mieć samą częstotliwość. Rekord z nieznanym pasmem i bez poprawnej częstotliwości MUST zostać odrzucony z przyczyną „nieznane pasmo”.

#### Scenario: Pasmo z częstotliwości
- **WHEN** użytkownik importuje rekord z `BAND` XYZ i `FREQ` 14.074
- **THEN** QSO ma pasmo 20M i częstotliwość 14074 kHz, a raport wymienia `BAND` jako pole dodatkowe

#### Scenario: Częstotliwość poza pasmami
- **WHEN** użytkownik importuje rekord z `BAND` XYZ i `FREQ` 27.205
- **THEN** QSO ma częstotliwość 27205 kHz i nie ma pasma

#### Scenario: Nieznane pasmo bez częstotliwości
- **WHEN** użytkownik importuje plik, którego rekord 3 ma `BAND` 11m i nie ma `FREQ`
- **THEN** rekord 3 nie trafia do logu i jest w problematycznych wpisach z przyczyną „nieznane pasmo”

### Requirement: Pasmo bez jednostki w imporcie ADIF
Gdy `BAND` jest samą liczbą, a `FREQ` leży w paśmie o tej samej liczbie, import SHALL przyjąć pasmo z `FREQ`. Gdy częstotliwości brakuje albo leży poza pasmami ADIF, import MUST dopisać `m` i przyjąć wynik, jeśli takie pasmo istnieje, a jeśli nie, uznać pasmo za nieznane. Poprawionego `BAND` raport MUST NOT wymieniać jako pola dodatkowego. Tak samo MUST być poprawiane `BAND_RX` według `FREQ_RX`.

#### Scenario: Liczba i częstotliwość
- **WHEN** użytkownik importuje rekord z `BAND` 20 i `FREQ` 14.074
- **THEN** QSO ma pasmo 20M i częstotliwość 14074 kHz, a raport nie wymienia `BAND` ani `FREQ`

#### Scenario: Liczba pasująca do kilku pasm
- **WHEN** użytkownik importuje rekord z `BAND` 6 i `FREQ` 5760
- **THEN** QSO ma pasmo 6CM i częstotliwość 5760000 kHz

#### Scenario: Liczba bez częstotliwości
- **WHEN** użytkownik importuje rekord z `BAND` 20 bez `FREQ`
- **THEN** QSO ma pasmo 20M

#### Scenario: Liczba bez pasma w metrach
- **WHEN** użytkownik importuje rekord z `BAND` 70 bez `FREQ`
- **THEN** rekord jest odrzucony z przyczyną „nieznane pasmo”

#### Scenario: Pasmo odbioru
- **WHEN** użytkownik importuje rekord z `BAND_RX` 70 i `FREQ_RX` 435.640
- **THEN** QSO ma pasmo odbioru 70CM i częstotliwość odbioru 435640 kHz

### Requirement: Pasmo sprzeczne z częstotliwością w imporcie ADIF
Rekord, w którym `BAND` i `FREQ` wskazują różne pasma ADIF, SHALL zostać odrzucony, a przyczyna MUST podawać oba. Dotyczy to także `BAND` będącego liczbą innego pasma niż pasmo z `FREQ`. Pozostałe rekordy pliku MUST zostać zaimportowane. `FREQ` spoza wszystkich pasm ADIF MUST NOT być sprzecznością: QSO ma wtedy pasmo z `BAND` i tę częstotliwość.

#### Scenario: Różne pasma
- **GIVEN** plik z trzema rekordami, z których drugi ma `BAND` 20m i `FREQ` 7.074
- **WHEN** użytkownik importuje plik
- **THEN** w logu są dwa nowe QSO, a rekord 2 jest w problematycznych wpisach z przyczyną „pasmo 20M nie zgadza się z częstotliwością 7.074 MHz”

#### Scenario: Liczba innego pasma
- **WHEN** użytkownik importuje rekord z `BAND` 20 i `FREQ` 7.074
- **THEN** rekord jest odrzucony z przyczyną „pasmo 20 nie zgadza się z częstotliwością 7.074 MHz”

#### Scenario: Częstotliwość za końcem pasma
- **WHEN** użytkownik importuje rekord z `BAND` 20m i `FREQ` 14.351
- **THEN** QSO ma pasmo 20M i częstotliwość 14351 kHz

### Requirement: Wpisy o pasmach z importu ADIF
Udany import, który poprawił pasma podane bez jednostki, SHALL dodać do Dziennika jeden wpis INFO z ich liczbą. Import, który odrzucił rekordy z nieznanym pasmem albo pasmem niezgodnym z częstotliwością, SHALL dodać jeden wpis WARN z liczbą obu przypadków. Pojedyncze rekordy MUST NOT mieć własnych wpisów.

#### Scenario: Poprawione i odrzucone pasma
- **WHEN** import poprawia 12 pasm, odrzuca 1 rekord z nieznanym pasmem i 2 rekordy z pasmem niezgodnym z częstotliwością
- **THEN** Dziennik ma wpis INFO `ADIF import: 12 band value(s) without unit corrected` i wpis WARN `ADIF import: records rejected: unknown band=1, band and frequency mismatch=2`

#### Scenario: Poprawne pasma
- **WHEN** wszystkie rekordy pliku mają poprawne i zgodne pasma
- **THEN** Dziennik nie ma żadnego z tych wpisów

### Requirement: Stany potwierdzeń w ADIF
Import SHALL zapisywać `QSL_RCVD`, `LOTW_QSL_RCVD` i `EQSL_QSL_RCVD` o wartości Y, N, R albo I jako stan potwierdzenia, bez rozróżniania wielkości liter, a V jako Y. Inna wartość oraz data odbioru przy stanie innym niż otrzymane MUST zostać polem dodatkowym. Eksport MUST zapisywać Y z datą oraz R i I, a N przez brak pola.

#### Scenario: Zamówione i pomijane potwierdzenie
- **WHEN** użytkownik importuje rekord z `QSL_RCVD` R i `LOTW_QSL_RCVD` I, a potem eksportuje log
- **THEN** raport nie wymienia tych pól jako dodatkowych, a rekord w nowym pliku ma `QSL_RCVD` R i `LOTW_QSL_RCVD` I

#### Scenario: Potwierdzenie zaliczone do dyplomu
- **WHEN** użytkownik importuje rekord z `LOTW_QSL_RCVD` V i `LOTW_QSLRDATE` 20261201
- **THEN** QSO ma otrzymane potwierdzenie LoTW z datą 2026-12-01

#### Scenario: Data przy stanie I
- **WHEN** użytkownik importuje rekord z `QSL_RCVD` I i `QSLRDATE` 20261201
- **THEN** QSO nie ma otrzymanej karty ani daty odbioru, a `QSLRDATE` jest polem dodatkowym

#### Scenario: Nieznany stan
- **WHEN** użytkownik importuje rekord z `EQSL_QSL_RCVD` X
- **THEN** QSO nie ma potwierdzenia eQSL, a `EQSL_QSL_RCVD` X jest polem dodatkowym

### Requirement: Numer 0 w ADIF
Import SHALL przyjmować `STX` i `SRX` równe 0 jako numery QSO, a eksport MUST je zapisywać. Wartość ujemna albo niebędąca liczbą całkowitą MUST zostać polem dodatkowym.

#### Scenario: Zero z pliku
- **WHEN** użytkownik importuje rekord z `STX` 0 i `SRX` 0, a potem eksportuje log
- **THEN** QSO ma numer nadany i odebrany 0, raport nie wymienia tych pól jako dodatkowych, a rekord w nowym pliku ma `STX` 0 i `SRX` 0

### Requirement: Zakres DXCC i stref własnej stacji w ADIF
Import SHALL przyjmować `MY_DXCC` od 0 do 999, `MY_CQ_ZONE` od 1 do 40 i `MY_ITU_ZONE` od 1 do 90. Wartość spoza zakresu MUST zostać polem dodatkowym i MUST NOT wpływać na wybór ani tworzenie Profilu QSO.

#### Scenario: Strefa spoza zakresu
- **WHEN** użytkownik importuje w Auto do pustego logu rekord ze `STATION_CALLSIGN` SP9XYZ i `MY_CQ_ZONE` 99
- **THEN** powstaje profil ze znakiem SP9XYZ bez strefy CQ, a raport wymienia `MY_CQ_ZONE` jako pole dodatkowe
