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
