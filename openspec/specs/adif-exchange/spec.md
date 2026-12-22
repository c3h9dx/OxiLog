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
Import SHALL pomijać rekord, gdy w logu albo wcześniej w tym samym pliku jest QSO z tym samym znakiem, pasmem i emisją, z czasem różnym najwyżej o 5 minut. Raport importu MUST podawać liczbę pominiętych duplikatów.

#### Scenario: Ponowny import tego samego pliku
- **GIVEN** plik zaimportowany już do logu
- **WHEN** użytkownik importuje ten sam plik ponownie
- **THEN** log nie dostaje nowych QSO, a raport podaje, że wszystkie rekordy są duplikatami

### Requirement: Raport importu
Po imporcie program SHALL pokazać raport: liczbę zaimportowanych QSO, duplikatów, rekordów odrzuconych (z numerami i powodami) oraz nazwy pól zachowanych jako dodatkowe z liczbą wystąpień. Import MUST być wykonany w całości albo wcale: błąd zapisu w trakcie MUST zostawić log bez QSO z tego importu.

#### Scenario: Pola dodatkowe w raporcie
- **GIVEN** plik, którego rekordy mają pola `NOTES` i `QSL_VIA`
- **WHEN** użytkownik importuje plik
- **THEN** raport wymienia `NOTES` i `QSL_VIA` jako pola zachowane w QSO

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
Eksport logu, do którego zaimportowano plik ADIF, SHALL zawierać wszystkie pola tego pliku poza `COUNTRY`, z wartościami równymi pierwotnym, z wyjątkiem zapisu częstotliwości, pasma, emisji i czasu, które MUST mieć to samo znaczenie w zapisie kanonicznym ADIF. Czas `TIME_ON` MUST być zapisywany zawsze z sekundami (`HHMMSS`), także gdy w pliku miał postać `HHMM`.

#### Scenario: Import i eksport
- **GIVEN** plik z rekordem zawierającym `NAME` Hans i `COMMENT` tnx QSO
- **WHEN** użytkownik importuje plik do pustego logu i eksportuje cały log
- **THEN** rekord w nowym pliku ma `NAME` Hans i `COMMENT` tnx QSO

#### Scenario: Czas z sekundami w eksporcie
- **GIVEN** plik z rekordem z `TIME_ON` 1830
- **WHEN** użytkownik importuje plik i eksportuje log
- **THEN** rekord w nowym pliku ma `TIME_ON` 183000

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
Eksport SHALL zapisywać stan wysłania każdego serwisu w polach ADIF ze stanów wysłania: „wysłane” z datą wysłania, „nie wysyłać” i „zmienione po wysłaniu”. Stan „do wysłania” MUST być zapisany wartością z importowanego pliku (N, R albo Q), a gdy QSO jej nie ma, bez pola stanu.

#### Scenario: Eksport wysłanego QSO
- **GIVEN** QSO ze stanem LoTW „wysłane” z datą 2026-12-01 i stanem Club Log „do wysłania” bez wartości z pliku
- **WHEN** użytkownik eksportuje log
- **THEN** rekord ma `LOTW_QSL_SENT` Y i `LOTW_QSLSDATE` 20261201 i nie ma pola `CLUBLOG_QSO_UPLOAD_STATUS`

#### Scenario: Zachowanie wartości z pliku
- **GIVEN** zaimportowany rekord z `LOTW_QSL_SENT` Q
- **WHEN** użytkownik eksportuje log
- **THEN** rekord ma `LOTW_QSL_SENT` Q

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

### Requirement: Brak znaku stacji w Auto odrzuca cały plik
Przed przyjęciem pliku Auto MUST sprawdzić STATION_CALLSIGN we wszystkich rekordach, również pomijanych później jako duplikaty. Brak lub pusty znak w dowolnym rekordzie MUST odrzucić cały import z informacją o polu i numerze rekordu. Odmowa i błąd zapisu MUST pozostawić liczbę QSO i profili bez zmian.

#### Scenario: Ostatni rekord bez znaku stacji
- **GIVEN** pierwszy rekord wymaga nowego profilu, a ostatni zawiera CALL i OPERATOR, lecz nie STATION_CALLSIGN
- **WHEN** operator rozpoczyna Auto
- **THEN** program zgłasza brak STATION_CALLSIGN w ostatnim rekordzie, zapisuje błąd ERROR i nie zapisuje żadnego profilu ani QSO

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
Profil tworzony przez Auto dla QSO z `CONTEST_ID` SHALL dostać nazwę zawodów z jedynej wczytanej definicji o tym identyfikatorze, bez rozróżniania wielkości liter. Gdy takiej definicji nie ma albo jest ich kilka, nazwą MUST być sam identyfikator. Profil dla QSO bez `CONTEST_ID` MUST dostać nazwę ze znaku stacji i lokatora. Nazwa MUST NOT wpływać na dopasowanie profilu.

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
