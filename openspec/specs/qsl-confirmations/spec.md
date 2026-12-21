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
Po imporcie program SHALL pokazać liczbę rekordów w pliku, liczbę potwierdzonych QSO, liczbę rekordów już wcześniej potwierdzonych i listę rekordów bez pasującego QSO. Import MUST NOT tworzyć nowych QSO ani zmieniać pól innych niż potwierdzenie danego rodzaju.

#### Scenario: Rekord bez pasującego QSO
- **GIVEN** plik eQSL z potwierdzeniem od OK1XYZ, którego nie ma w logu
- **WHEN** użytkownik importuje plik
- **THEN** raport pokazuje OK1XYZ na liście rekordów bez pasującego QSO, a log nie zmienia się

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
