# qsl-confirmations Specification

## Purpose

Określa potwierdzenia łączności (LoTW, eQSL, karta QSL) zapisywane w QSO, ich ręczną edycję oraz import potwierdzeń z plików ADIF pobranych z serwisów.

## Requirements

### Requirement: Potwierdzenia w QSO
QSO SHALL przechowywać trzy niezależne potwierdzenia otrzymane od korespondenta: LoTW, eQSL i kartę QSL, każde jako „otrzymane” albo „nieotrzymane”, z datą otrzymania. Nowe QSO MUST mieć wszystkie potwierdzenia nieotrzymane.

#### Scenario: Nowe QSO
- **WHEN** użytkownik zapisuje nowe QSO
- **THEN** QSO nie ma żadnego otrzymanego potwierdzenia

### Requirement: Edycja potwierdzeń
W Edycji QSO użytkownik SHALL móc oznaczyć każde potwierdzenie jako otrzymane albo nieotrzymane i ustawić datę otrzymania. Oznaczenie jako otrzymane bez podanej daty MUST zapisać bieżącą datę UTC.

#### Scenario: Otrzymana karta QSL
- **GIVEN** QSO bez potwierdzeń
- **WHEN** użytkownik zaznacza w Edycji QSO otrzymaną kartę QSL i zapisuje QSO
- **THEN** QSO ma potwierdzenie kartą z dzisiejszą datą

### Requirement: Import potwierdzeń z ADIF
Program SHALL importować potwierdzenia ADIF ze wskazanego przez użytkownika źródła (LoTW lub eQSL) z datą z pliku. Rekord MUST pasować do QSO według znaku (bez rozróżniania wielkości liter), pasma, grupy emisji i czasu (±30 min). Dokładna emisja MUST mieć pierwszeństwo, a wśród kandydatów o tym samym priorytecie decyduje najmniejsza różnica czasu. Każde QSO MUST pasować do najwyżej jednego rekordu z danego pliku.

#### Scenario: Import raportu LoTW
- **GIVEN** QSO z DL1ABC na 20M w CW o 12:34 UTC bez potwierdzeń
- **WHEN** użytkownik importuje plik LoTW z potwierdzeniem DL1ABC, 20M, CW, 12:40 UTC, data otrzymania 2026-12-10
- **THEN** QSO ma potwierdzenie LoTW z datą 2026-12-10

#### Scenario: Dwa QSO w tej samej minucie
- **GIVEN** niepotwierdzone QSO z J61SY na 160M w FT8 o 21:42:27 UTC i w FT4 o 21:42:28 UTC
- **WHEN** użytkownik importuje plik LoTW z dwoma potwierdzeniami J61SY na 160M o 21:42 UTC: jednym w FT4 i jednym w FT8
- **THEN** oba QSO mają potwierdzenie LoTW, a raport pokazuje 2 potwierdzone QSO i 0 już wcześniej potwierdzonych

### Requirement: Raport z importu
Po imporcie program SHALL pokazać liczbę rekordów w pliku, liczbę potwierdzonych QSO, liczbę rekordów już wcześniej potwierdzonych i liczbę rekordów bez pasującego QSO, a przy imporcie LoTW także liczbę QSO ze zmienionymi danymi korespondenta. Import MUST NOT tworzyć nowych QSO ani zmieniać pól innych niż potwierdzenie danego rodzaju i dane korespondenta z potwierdzeń LoTW. Zmiana danych korespondenta MUST NOT zmieniać stanów wysłania do serwisów.

#### Scenario: Rekord bez pasującego QSO
- **GIVEN** plik eQSL z potwierdzeniem od OK1XYZ, którego nie ma w logu
- **WHEN** użytkownik importuje plik
- **THEN** raport podaje 1 rekord bez pasującego QSO, a log nie zmienia się

#### Scenario: Dane z LoTW w raporcie
- **GIVEN** dwa niepotwierdzone QSO bez lokatora, oba ze stanem Club Log „wysłane”
- **WHEN** użytkownik importuje plik LoTW z potwierdzeniami obu QSO, z których jedno ma `GRIDSQUARE` FK93
- **THEN** raport pokazuje 2 potwierdzone QSO i 1 QSO ze zmienionymi danymi korespondenta, a oba QSO mają nadal stan Club Log „wysłane”

### Requirement: Niepoprawny plik importu
Gdy plik nie jest poprawnym plikiem ADIF, program SHALL odmówić importu ze wskazaniem przyczyny i MUST NOT zmieniać żadnego QSO.

#### Scenario: Plik innego rodzaju
- **WHEN** użytkownik wskazuje do importu plik tekstowy, który nie jest ADIF
- **THEN** program informuje, że plik nie jest plikiem ADIF, a log nie zmienia się

### Requirement: Stan wysłania QSO do serwisów
QSO SHALL przechowywać osobny stan wysłania do LoTW, eQSL i Club Log: „do wysłania”, „wysłane” z datą wysłania albo „nie wysyłać”. Stan Club Log MAY być także „zmienione po wysłaniu”. Nowe QSO, także zapisane z WSJT-X, MUST mieć wszystkie stany „do wysłania”.

#### Scenario: Nowe QSO
- **WHEN** użytkownik zapisuje nowe QSO w New QSO
- **THEN** QSO ma stan „do wysłania” dla LoTW, eQSL i Club Log

### Requirement: Edycja stanu wysłania
W Edycji QSO użytkownik SHALL móc ustawić stan wysłania do każdego serwisu i datę wysłania. Ustawienie „wysłane” bez podanej daty MUST zapisać bieżącą datę UTC. Edycja QSO MUST NOT zmieniać stanu wysłania, którego użytkownik nie zmienił.

#### Scenario: Wyłączenie QSO z wysyłki
- **GIVEN** QSO ze stanem LoTW „do wysłania”
- **WHEN** użytkownik ustawia w Edycji QSO stan LoTW „nie wysyłać” i zapisuje QSO
- **THEN** QSO ma stan LoTW „nie wysyłać”, a stany eQSL i Club Log bez zmian

#### Scenario: Ręczne oznaczenie wysłania
- **GIVEN** QSO ze stanem eQSL „do wysłania”
- **WHEN** użytkownik ustawia w Edycji QSO stan eQSL „wysłane” bez daty i zapisuje QSO
- **THEN** QSO ma stan eQSL „wysłane” z dzisiejszą datą UTC

### Requirement: Zmiana QSO po wysłaniu do Club Log
Gdy użytkownik zmieni w Edycji QSO którekolwiek pole łączności QSO ze stanem Club Log „wysłane”, program SHALL zapisać stan Club Log „zmienione po wysłaniu”. Zmiana pól łączności MUST NOT zmieniać stanów LoTW i eQSL ani stanu Club Log innego niż „wysłane”. Komentarz QSO nie jest polem łączności i nie trafia do Club Log, więc jego zmiana MUST NOT zmieniać stanu Club Log.

#### Scenario: Poprawka raportu po wysłaniu
- **GIVEN** QSO ze stanem Club Log „wysłane” i stanem LoTW „wysłane”
- **WHEN** użytkownik zmienia w Edycji QSO raport RST odebrany i zapisuje QSO
- **THEN** QSO ma stan Club Log „zmienione po wysłaniu” i stan LoTW „wysłane”

#### Scenario: Zmiana tylko potwierdzenia
- **GIVEN** QSO ze stanem Club Log „wysłane”
- **WHEN** użytkownik zaznacza w Edycji QSO otrzymaną kartę QSL i zapisuje QSO
- **THEN** stan Club Log pozostaje „wysłane”

#### Scenario: Zmiana komentarza po wysłaniu
- **GIVEN** QSO ze stanem Club Log „wysłane”
- **WHEN** użytkownik zmienia w Edycji QSO komentarz i zapisuje QSO
- **THEN** stan Club Log pozostaje „wysłane”

### Requirement: Wpis o zmianie QSO po wysłaniu
Gdy program zmieni stan Club Log na „zmienione po wysłaniu”, OxiLog SHALL dodać wpis INFO ze znakiem korespondenta i czasem QSO.

#### Scenario: Wpis po poprawce
- **GIVEN** QSO z DL1ABC o 12:34 UTC ze stanem Club Log „wysłane”
- **WHEN** użytkownik zmienia w Edycji QSO pasmo i zapisuje QSO
- **THEN** Dziennik ma wpis INFO, że QSO z DL1ABC z 12:34 UTC zostało zmienione po wysłaniu do Club Log

### Requirement: Dane korespondenta z potwierdzeń LoTW
Przy imporcie potwierdzeń LoTW, z pobrania z serwisu i z pliku, program SHALL zapisać w QSO dopasowanym do rekordu z `QSL_RCVD` Y dane korespondenta z tego rekordu, także gdy QSO było już potwierdzone. `DXCC`, `CQZ` i `ITUZ` MUST zastąpić wartości QSO. `GRIDSQUARE`, `STATE`, `CNTY` i `IOTA` MUST trafić do QSO tylko wtedy, gdy to pole QSO jest puste. Niepoprawną wartość pola program MUST pominąć. Import potwierdzeń eQSL i kart MUST NOT zmieniać tych pól.

#### Scenario: DXCC z LoTW zastępuje wyliczone ze znaku
- **GIVEN** QSO z J61SY na 160M w FT8 o 22:15 UTC z DXCC 96, strefą CQ 9 i bez lokatora
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `DXCC` 097, `CQZ` 08, `ITUZ` 11 i `GRIDSQUARE` FK93
- **THEN** QSO ma DXCC 97, kontynent NA z listy krajów, strefę CQ 8, strefę ITU 11 i lokator FK93

#### Scenario: Lokator w QSO zostaje
- **GIVEN** potwierdzone QSO z lokatorem FK93lu i bez stanu
- **WHEN** użytkownik importuje plik LoTW z rekordem tego QSO z `GRIDSQUARE` FK93 i `STATE` NY
- **THEN** QSO ma nadal lokator FK93lu, a stan NY

#### Scenario: Hrabstwo i IOTA
- **GIVEN** QSO z W1AW bez hrabstwa i bez IOTA
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `CNTY` CT,HARTFORD i `IOTA` NA-046
- **THEN** QSO ma hrabstwo CT,HARTFORD i IOTA NA-046

#### Scenario: Niepoprawna strefa
- **GIVEN** QSO ze strefą CQ 5
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `CQZ` 55
- **THEN** QSO ma nadal strefę CQ 5

### Requirement: Kontynent po zmianie DXCC z LoTW
Gdy import potwierdzeń LoTW zmieni DXCC w QSO, program SHALL ustawić kontynent nowego DXCC według listy krajów. Dla DXCC spoza listy krajów albo bez wczytanej listy kontynent MUST być pusty. Pole `COUNTRY` rekordu MUST NOT być zapisywane w QSO.

#### Scenario: Kraj skreślony
- **GIVEN** QSO z DXCC 230 i kontynentem EU
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `DXCC` 081 i `COUNTRY` GERMANY, a lista krajów nie ma DXCC 81
- **THEN** QSO ma DXCC 81 i pusty kontynent, a wartość GERMANY nie jest nigdzie zapisana w QSO

### Requirement: Wpis o zmianie danych z LoTW
Gdy import potwierdzeń LoTW zmieni w QSO niepustą wartość DXCC, strefy CQ albo strefy ITU na inną, OxiLog SHALL dodać wpis WARN ze znakiem korespondenta, czasem QSO, nazwą pola oraz starą i nową wartością, np. `LoTW: J61SY 2026-11-10 22:15 UTC: DXCC 96 -> 97`. Wpisanie wartości do pustego pola i zapis tej samej wartości MUST NOT dawać wpisu WARN.

#### Scenario: Zmiana DXCC
- **GIVEN** QSO z J61SY z 2026-11-10 22:15 UTC z DXCC 96
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `DXCC` 097
- **THEN** Dziennik ma wpis WARN `LoTW: J61SY 2026-11-10 22:15 UTC: DXCC 96 -> 97`

#### Scenario: Ta sama wartość
- **GIVEN** QSO z DXCC 97 i strefą CQ 8
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `DXCC` 097 i `CQZ` 08
- **THEN** Dziennik nie ma wpisu WARN o tym QSO

### Requirement: Propagacja, satelita i lokatory graniczne z LoTW
`PROP_MODE`, `SAT_NAME` i `VUCC_GRIDS` z potwierdzenia LoTW należą do danych korespondenta z LoTW i SHALL trafić do QSO tylko wtedy, gdy to pole QSO jest puste. `SAT_NAME` MUST trafić tylko do QSO, którego propagacja po imporcie to SAT. Niepoprawną wartość program MUST pominąć.

#### Scenario: Propagacja i satelita z LoTW
- **GIVEN** QSO z DL1ABC na 2M bez propagacji i satelity
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `PROP_MODE` SAT i `SAT_NAME` RS-44
- **THEN** QSO ma propagację SAT i satelitę RS-44

#### Scenario: Wpisana propagacja zostaje
- **GIVEN** QSO na 6M z propagacją ES
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `PROP_MODE` F2
- **THEN** QSO ma nadal propagację ES

### Requirement: Zgodność lokatorów uzupełnianych z LoTW
Import potwierdzeń LoTW MUST NOT wpisać do QSO lokatorów granicznych, które nie zawierają lokatora QSO, ani lokatora, który nie należy do lokatorów granicznych QSO.

#### Scenario: Lokatory graniczne z LoTW
- **GIVEN** QSO na 2M z lokatorem JO90ab bez lokatorów granicznych
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `VUCC_GRIDS` JO90,JO91
- **THEN** QSO ma lokatory graniczne JO90,JO91 i nadal lokator JO90ab

#### Scenario: Lokatory graniczne niezgodne z QSO
- **GIVEN** QSO na 2M z lokatorem JO80 bez lokatorów granicznych
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `VUCC_GRIDS` JO90,JO91
- **THEN** QSO ma nadal lokator JO80 i nie ma lokatorów granicznych

#### Scenario: Lokator spoza lokatorów granicznych QSO
- **GIVEN** QSO na 2M z lokatorami granicznymi JO90,JO91 i bez lokatora
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `GRIDSQUARE` JO80
- **THEN** QSO nadal nie ma lokatora, a lokatory graniczne to JO90,JO91

### Requirement: Pola bez wpływu na stan Club Log
Moc, propagacja, nazwa satelity, pasmo i częstotliwość odbioru oraz lokatory graniczne nie trafiają do Club Log i nie są polami łączności w rozumieniu stanu wysłania. Ich zmiana w Edycji QSO MUST NOT zmieniać stanu Club Log.

#### Scenario: Zmiana propagacji po wysłaniu
- **GIVEN** QSO ze stanem Club Log „wysłane”
- **WHEN** użytkownik zmienia w Edycji QSO propagację na SAT i zapisuje QSO
- **THEN** stan Club Log pozostaje „wysłane”

#### Scenario: Zmiana mocy po wysłaniu
- **GIVEN** QSO ze stanem Club Log „wysłane”
- **WHEN** użytkownik zmienia w Edycji QSO moc i zapisuje QSO
- **THEN** stan Club Log pozostaje „wysłane”

### Requirement: Ostrzeżenie o lokatorze niezgodnym z LoTW
Gdy po imporcie potwierdzenia LoTW QSO z kategorii VUCC ma lokator, którego pierwszych czterech znaków nie ma wśród lokatorów tego potwierdzenia, OxiLog SHALL dodać wpis WARN ze znakiem korespondenta, czasem QSO i lokatorami z logu i z LoTW, np. `LoTW: DL1ABC 2026-11-10 22:15 UTC: grid JO91 in the log, JO90 in LoTW`. Lokator QSO MUST NOT się zmienić. Rekord bez lokatora i QSO spoza kategorii VUCC MUST NOT dawać wpisu.

#### Scenario: Inny lokator w LoTW
- **GIVEN** QSO z DL1ABC z 2026-11-10 22:15 UTC na 2M z lokatorem JO91
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `GRIDSQUARE` JO90
- **THEN** Dziennik ma wpis WARN `LoTW: DL1ABC 2026-11-10 22:15 UTC: grid JO91 in the log, JO90 in LoTW`, a QSO ma nadal lokator JO91

#### Scenario: Dokładniejszy lokator w logu
- **GIVEN** QSO na 2M z lokatorem JO90ab
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `GRIDSQUARE` JO90
- **THEN** Dziennik nie ma wpisu WARN o lokatorze tego QSO

#### Scenario: Niezgodny lokator na KF
- **GIVEN** QSO na 20M z lokatorem JO91
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `GRIDSQUARE` JO90
- **THEN** Dziennik nie ma wpisu WARN o lokatorze tego QSO

### Requirement: Rekordy bez pasującego QSO jako problematyczne wpisy
Rekordy bez pasującego QSO SHALL być problematycznymi wpisami (`adif-exchange`), w kolejności z pliku, po imporcie z pliku i po pobraniu z serwisu. Rekordy już wcześniej potwierdzone i rekordy LoTW bez potwierdzenia MUST NOT być problematycznymi wpisami.

#### Scenario: Komentarz i rekord
- **GIVEN** plik eQSL z potwierdzeniem od OK1XYZ, którego nie ma w logu
- **WHEN** użytkownik importuje plik i otwiera problematyczne wpisy
- **THEN** okno ma rekord OK1XYZ ze wszystkimi polami z pliku i komentarz o braku pasującego QSO

#### Scenario: Pobranie z serwisu
- **GIVEN** skrzynka eQSL z potwierdzeniem od OK1XYZ, którego nie ma w logu
- **WHEN** użytkownik pobiera potwierdzenia z eQSL
- **THEN** podsumowanie ma przycisk „Pokaż problematyczne (1)”

#### Scenario: Rekord LoTW bez potwierdzenia
- **WHEN** plik LoTW ma rekord z `QSL_RCVD` N
- **THEN** raport liczy go jako pominięty, a problematyczne wpisy go nie zawierają

### Requirement: Stan własnej karty QSL
QSO SHALL przechowywać stan karty QSL wysyłanej do korespondenta: „niewysłana”, „poproszono o kartę”, „w kolejce do druku”, „wysłana” albo „nie wysyłać”. Data wysłania MUST być zapisana tylko przy „wysłana”. Nowe QSO, także zapisane z WSJT-X, MUST mieć stan „niewysłana”. Stan własnej karty MUST NOT wpływać na potwierdzenia QSO ani na stany wysłania do serwisów.

#### Scenario: Nowe QSO
- **WHEN** użytkownik zapisuje nowe QSO
- **THEN** QSO ma własną kartę „niewysłana”, bez daty, drogi i managera

#### Scenario: Wysłana karta nie potwierdza
- **GIVEN** jedyne QSO z krajem DXCC, bez otrzymanych potwierdzeń
- **WHEN** użytkownik ustawia własną kartę jako „wysłana”
- **THEN** kraj jest nadal niepotwierdzony

### Requirement: Droga wysłania i manager QSL
QSO SHALL przechowywać drogę wysłania własnej karty (biuro, direct albo elektronicznie) i managera QSL korespondenta jako tekst. Obie dane MAY być puste i MUST być niezależne od stanu karty.

#### Scenario: Droga przed wysłaniem
- **GIVEN** QSO z kartą „niewysłana”
- **WHEN** użytkownik ustawia drogę „biuro” i managera SP9ZZ, a potem zapisuje QSO
- **THEN** QSO ma drogę „biuro” i managera SP9ZZ, a karta jest nadal „niewysłana”

### Requirement: Edycja własnej karty QSL
W Edycji QSO użytkownik SHALL móc ustawić stan, datę wysłania, drogę i managera. Ustawienie „wysłana” bez daty MUST zapisać bieżącą datę UTC, a zmiana na inny stan MUST usunąć datę. Niepoprawna data MUST uniemożliwić zapis ze wskazaniem pola. Zapis innych pól MUST NOT zmieniać danych karty, których użytkownik nie zmienił.

#### Scenario: Karta do druku
- **GIVEN** QSO z kartą „niewysłana”
- **WHEN** użytkownik ustawia stan „w kolejce do druku” i zapisuje QSO
- **THEN** QSO ma stan „w kolejce do druku” bez daty

#### Scenario: Karta wysłana bez daty
- **GIVEN** QSO z kartą „w kolejce do druku”
- **WHEN** użytkownik ustawia stan „wysłana” bez daty i zapisuje QSO
- **THEN** QSO ma stan „wysłana” z dzisiejszą datą UTC

#### Scenario: Cofnięcie wysłania
- **GIVEN** QSO z kartą „wysłana” z datą 2026-12-01
- **WHEN** użytkownik ustawia stan „w kolejce do druku” i zapisuje QSO
- **THEN** QSO ma stan „w kolejce do druku” bez daty

#### Scenario: Edycja innego pola
- **GIVEN** zaimportowane QSO z kartą „wysłana” bez daty
- **WHEN** użytkownik zmienia raport odebrany i zapisuje QSO
- **THEN** karta jest nadal „wysłana” bez daty

### Requirement: Własna karta bez wpływu na stan Club Log
Dane własnej karty nie trafiają do Club Log i nie są polami łączności w rozumieniu stanu wysłania. Ich zmiana w Edycji QSO MUST NOT zmieniać stanu Club Log.

#### Scenario: Karta wysłana po wysyłce do Club Log
- **GIVEN** QSO ze stanem Club Log „wysłane”
- **WHEN** użytkownik ustawia własną kartę jako „wysłana” i zapisuje QSO
- **THEN** stan Club Log pozostaje „wysłane”

### Requirement: DXCC 0 w potwierdzeniach LoTW
Import potwierdzeń LoTW SHALL przyjmować `DXCC` 0 z rekordu tak jak numer kraju: MUST zastąpić nim DXCC w QSO, a kontynent MUST być wtedy pusty. Numer kraju z rekordu MUST tak samo zastąpić DXCC 0 w QSO. Zmiana zapisanej wartości w obie strony MUST dawać wpis WARN. Rekord bez `DXCC` albo z wartością spoza 0–999 MUST NOT zmieniać DXCC ani kontynentu w QSO.

#### Scenario: Zero z LoTW zastępuje kraj
- **GIVEN** QSO z SP9ABC/MM z 2026-02-15 09:14 UTC z DXCC 269 i kontynentem EU
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `DXCC` 0
- **THEN** QSO jest potwierdzone, ma DXCC 0 i pusty kontynent, a Dziennik ma wpis WARN `LoTW: SP9ABC/MM 2026-02-15 09:14 UTC: DXCC 269 -> 0`

#### Scenario: Zero z LoTW przy pustym DXCC
- **GIVEN** QSO z SP9ABC/MM bez DXCC
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `DXCC` 0
- **THEN** QSO ma DXCC 0, a Dziennik nie ma wpisu WARN o zmianie DXCC

#### Scenario: Kraj z LoTW zastępuje zero
- **GIVEN** QSO z EA5HRT/P z 2026-02-15 09:14 UTC z DXCC 0 i wczytana lista krajów
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `DXCC` 281
- **THEN** QSO ma DXCC 281 i kontynent EU, a Dziennik ma wpis WARN `LoTW: EA5HRT/P 2026-02-15 09:14 UTC: DXCC 0 -> 281`

#### Scenario: Rekord bez DXCC
- **GIVEN** QSO z DXCC 230 i kontynentem EU
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO bez pola `DXCC`
- **THEN** QSO jest potwierdzone i ma nadal DXCC 230 i kontynent EU

### Requirement: Potwierdzenie zamówione i pomijane
Potwierdzenie nieotrzymane SHALL zachowywać stan ADIF: N (brak), R (zamówione) albo I (pomijane). Stany R i I MUST NOT liczyć się jako potwierdzenie QSO. Edycja QSO MUST NOT zmieniać stanu, którego użytkownik nie zmienił. Oznaczenie jako otrzymane oraz potwierdzenie z LoTW albo eQSL MUST zastąpić R i I, a cofnięcie otrzymanego MUST zapisać N.

#### Scenario: Zamówiona karta w dyplomach
- **GIVEN** jedyne QSO z krajem DXCC, z zaimportowanym `QSL_RCVD` R
- **WHEN** użytkownik otwiera okno DXCC
- **THEN** kraj jest zrobiony, ale niepotwierdzony

#### Scenario: Edycja innego pola
- **GIVEN** QSO z zaimportowanym `QSL_RCVD` R
- **WHEN** użytkownik zmienia w Edycji QSO imię korespondenta i zapisuje QSO, a potem eksportuje log
- **THEN** rekord ma nadal `QSL_RCVD` R

#### Scenario: Potwierdzenie z LoTW
- **GIVEN** QSO z zaimportowanym `LOTW_QSL_RCVD` R
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO
- **THEN** QSO ma otrzymane potwierdzenie LoTW z datą z LoTW

#### Scenario: Cofnięcie potwierdzenia
- **GIVEN** QSO z otrzymaną kartą QSL
- **WHEN** użytkownik odznacza w Edycji QSO otrzymaną kartę i zapisuje QSO
- **THEN** QSO ma kartę nieotrzymaną, w stanie N, bez daty
