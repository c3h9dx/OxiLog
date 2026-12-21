# sota-export Specification

## Purpose

Operator zapisuje łączności SOTA z logu (aktywacje, łowy i S2S) do pliku CSV w formacie V2, który przyjmuje baza SOTA przy jednorazowym wgrywaniu wielu łączności.

## Requirements

### Requirement: Zakres i plik eksportu SOTA
Polecenie Dyplomy → Eksportuj SOTA CSV… SHALL otwierać okno wyboru zakresu: cały log albo QSO widoczne w oknie Log po bieżących filtrach, z liczbą QSO każdego zakresu. Po zatwierdzeniu program SHALL otworzyć okno zapisu pliku z domyślną nazwą `<nazwa logu>-sota-RRRR-MM-DD.csv` (data UTC). Anulowanie okna zapisu MUST NOT tworzyć pliku.

#### Scenario: Eksport po filtrze
- **GIVEN** okno Log z filtrem pasma 20M i QSO SOTA na 20M i 40M
- **WHEN** operator wybiera zakres „widoczne w oknie Log” i zapisuje plik
- **THEN** plik zawiera tylko QSO SOTA z 20M

#### Scenario: Domyślna nazwa pliku
- **GIVEN** otwarty log `Wyprawy.oxilog`, dzień UTC 2026-12-21
- **WHEN** operator zatwierdza zakres
- **THEN** okno zapisu proponuje nazwę `Wyprawy-sota-2026-12-21.csv`

### Requirement: QSO w eksporcie SOTA
Eksport SHALL obejmować każde QSO z wybranego zakresu, które ma efektywną referencję własnego szczytu (`MY_SOTA_REF`, z profilu albo nadpisaną w QSO), referencję szczytu korespondenta (`SOTA_REF`) albo obie. QSO bez żadnej z tych referencji MUST NOT trafiać do pliku. Aktywacje, łowy i łączności S2S SHALL być w jednym pliku.

#### Scenario: Aktywacja, łów i S2S
- **GIVEN** QSO z własnym szczytem SP/BZ-001, QSO tylko ze szczytem korespondenta OK/KR-001, QSO z oboma szczytami i QSO bez referencji SOTA
- **WHEN** operator eksportuje cały log
- **THEN** plik ma trzy wiersze, a QSO bez referencji SOTA nie ma w pliku

#### Scenario: Szczyt z profilu
- **GIVEN** profil QSO z `MY_SOTA_REF` SP/BZ-001 i QSO tego profilu bez nadpisania
- **WHEN** operator eksportuje log
- **THEN** wiersz tego QSO ma własny szczyt SP/BZ-001

### Requirement: Wiersz pliku SOTA
Plik SHALL nie mieć nagłówka, a każdy wiersz MUST opisywać jedno QSO i kończyć się CR LF. Wiersz MUST mieć 10 pól oddzielonych przecinkami w kolejności: `V2`, własny znak, własny szczyt, data, czas, pasmo, emisja, znak korespondenta, szczyt korespondenta, notatka. Znaki MUST być wielkimi literami. Pole szczytu bez referencji MUST być puste. Data MUST mieć postać `DD/MM/YY`, a czas UTC `HHMM` (zegar 24-godzinny).

#### Scenario: Wiersz aktywacji
- **GIVEN** QSO stacji SP9ABC/P ze szczytu SP/BZ-001 z G4ELZ 2026-12-20 12:02 UTC na 7,032 MHz w CW, bez szczytu korespondenta i bez komentarza
- **WHEN** operator eksportuje log
- **THEN** wiersz to `V2,SP9ABC/P,SP/BZ-001,20/12/26,1202,7.032MHz,CW,G4ELZ,,` zakończony CR LF

#### Scenario: Wiersz łowu
- **GIVEN** QSO stacji SP9ABC bez własnego szczytu z OK1ABC/P ze szczytu OK/KR-001
- **WHEN** operator eksportuje log
- **THEN** trzecie pole wiersza jest puste, a dziewiąte ma OK/KR-001

### Requirement: Pasmo w pliku SOTA
Pole pasma SHALL zawierać częstotliwość QSO w MHz z kropką dziesiętną, bez zer na końcu, z co najmniej jednym i co najwyżej trzema miejscami po kropce, i z przyrostkiem `MHz`, np. `14.062MHz` albo `7.0MHz`.

#### Scenario: QSO z częstotliwością
- **GIVEN** QSO na 145,500 MHz
- **WHEN** operator eksportuje log
- **THEN** pole pasma ma `145.5MHz`

### Requirement: Pasmo bez częstotliwości w pliku SOTA
QSO bez częstotliwości MUST dostać w polu pasma wartość z listy SOTA: 160M `1.8MHz`, 80M `3.5MHz`, 60M `5MHz`, 40M `7MHz`, 30M `10MHz`, 20M `14MHz`, 17M `18MHz`, 15M `21MHz`, 12M `24MHz`, 10M `28MHz`, 6M `50MHz`, 2M `144MHz`, 70CM `432MHz`, 23CM `1240MHz`. Dla innych pasm MUST to być dolna granica pasma w MHz w zapisie częstotliwości.

#### Scenario: QSO tylko z pasmem
- **GIVEN** QSO na paśmie 2M bez częstotliwości
- **WHEN** operator eksportuje log
- **THEN** pole pasma ma `144MHz`

#### Scenario: Pasmo spoza listy SOTA
- **GIVEN** QSO na paśmie 4M bez częstotliwości
- **WHEN** operator eksportuje log
- **THEN** pole pasma ma `70.0MHz`

### Requirement: Emisja w pliku SOTA
Pole emisji SHALL mieć jedną z wartości SOTA: CW dla CW i CWR, SSB dla SSB, USB i LSB, FM, AM, DV dla fonii cyfrowej (DIGITALVOICE, DSTAR, DMR, C4FM, FREEDV, M17), Other dla ATV, SSTV, FAX i PHONE oraz Data dla pozostałych emisji cyfrowych (np. FT8, FT4, RTTY, PSK31).

#### Scenario: Wstęga i emisja cyfrowa
- **GIVEN** QSO w USB i QSO w FT8
- **WHEN** operator eksportuje log
- **THEN** pierwsze ma emisję `SSB`, a drugie `Data`

#### Scenario: Fonia cyfrowa
- **GIVEN** QSO w DMR
- **WHEN** operator eksportuje log
- **THEN** wiersz ma emisję `DV`

### Requirement: Notatka w pliku SOTA
Pole notatki SHALL zawierać komentarz QSO (kolumna `comment`, ADIF `COMMENT`), bez spacji na brzegach, a bez komentarza pozostać puste. Znaki nowego wiersza MUST zostać zastąpione spacją, a cudzysłowy apostrofem. Notatka z przecinkiem lub tabulatorem MUST być w całości w cudzysłowie.

#### Scenario: Komentarz z przecinkiem
- **GIVEN** QSO z komentarzem `Dave, PSE QSL direct`
- **WHEN** operator eksportuje log
- **THEN** ostatnie pole wiersza to `"Dave, PSE QSL direct"`

#### Scenario: Komentarz z cudzysłowem
- **GIVEN** QSO z komentarzem `antena "GP"`
- **WHEN** operator eksportuje log
- **THEN** ostatnie pole wiersza to `antena 'GP'`

### Requirement: Kolejność wierszy SOTA
Wiersze SHALL być w kolejności chronologicznej czasu QSO, niezależnie od sortowania okna Log. Dzięki temu łączności jednej aktywacji występują bezpośrednio po sobie.

#### Scenario: Log posortowany malejąco
- **GIVEN** okno Log posortowane od najnowszych i trzy QSO SOTA z 10:00, 10:05 i 10:10 UTC
- **WHEN** operator eksportuje QSO widoczne w oknie Log
- **THEN** wiersze w pliku idą od 10:00 do 10:10

### Requirement: Pomijane QSO w eksporcie SOTA
QSO SOTA bez efektywnego własnego znaku albo z własnym znakiem lub znakiem korespondenta zawierającym spację MUST NOT trafiać do pliku. Komunikat o zapisie MUST podawać liczbę pominiętych QSO. Gdy w zakresie nie ma żadnego QSO SOTA do zapisania, program MUST NOT zostawiać pliku i SHALL pokazać komunikat, że nie ma QSO z referencją SOTA.

#### Scenario: QSO bez własnego znaku
- **GIVEN** dwa QSO SOTA, z czego jedno bez własnego znaku w QSO i w profilu
- **WHEN** operator eksportuje log
- **THEN** plik ma jeden wiersz, a komunikat podaje 1 zapisane i 1 pominięte QSO

#### Scenario: Brak QSO SOTA
- **GIVEN** zakres bez QSO z referencją SOTA
- **WHEN** operator zapisuje plik
- **THEN** pliku nie ma, a pasek stanu mówi, że w zakresie nie ma QSO z referencją SOTA

### Requirement: Aktywacja w kilku dniach UTC
Plik SHALL być zawsze jeden. Gdy ten sam własny szczyt występuje w zapisanym pliku w więcej niż jednym dniu UTC, program MUST po zapisie pokazać ostrzeżenie z tym szczytem i jego datami. Ostrzeżenie MUST mówić, że baza SOTA potraktuje te łączności jako jedną aktywację i plik trzeba podzielić na dni przed wysłaniem.

#### Scenario: Ten sam szczyt w dwa dni
- **GIVEN** QSO ze szczytu SP/BZ-001 20 i 21 grudnia 2026 UTC
- **WHEN** operator eksportuje log
- **THEN** plik zawiera oba dni, a ostrzeżenie podaje SP/BZ-001 z datami 20/12/26 i 21/12/26

#### Scenario: Różne szczyty w różne dni
- **GIVEN** QSO ze szczytu SP/BZ-001 20 grudnia i ze szczytu SP/BZ-002 21 grudnia
- **WHEN** operator eksportuje log
- **THEN** nie ma ostrzeżenia o aktywacji w kilku dniach

### Requirement: Błąd zapisu pliku SOTA
Gdy zapis pliku się nie powiedzie, program MUST pokazać błąd z przyczyną i MUST usunąć niepełny plik. Log MUST pozostać bez zmian.

#### Scenario: Katalog bez prawa zapisu
- **GIVEN** wybrany plik w katalogu bez prawa zapisu
- **WHEN** operator zapisuje eksport
- **THEN** program pokazuje błąd zapisu z przyczyną, a niepełnego pliku nie ma

### Requirement: Eksport SOTA w Dzienniku
Każdy eksport SOTA SHALL mieć wpisy w Dzienniku ze źródłem `sota`: INFO z komunikatem o zapisie (liczba zapisanych i pominiętych QSO, ścieżka), WARN z ostrzeżeniem o aktywacji w kilku dniach i ERROR z błędem zapisu. Te wpisy MUST mieć postać przetłumaczoną, taką jak komunikat w oknie lub na pasku stanu. Każde pominięte QSO SHALL mieć wpis WARN po angielsku ze znakiem korespondenta, czasem UTC i powodem. Wpisy MUST NOT zawierać treści notatek ani innych danych, których program nie może ujawniać.

#### Scenario: Eksport z pominiętym QSO
- **GIVEN** eksport zapisał 41 QSO i pominął QSO z DL1ABC z 2026-12-20T12:02:00Z bez własnego znaku
- **WHEN** operator otwiera Dziennik
- **THEN** jest WARN `SOTA export skipped QSO with DL1ABC 2026-12-20T12:02:00Z: no station callsign` i INFO z komunikatem o zapisie 41 QSO z 1 pominiętym

#### Scenario: Notatka poza Dziennikiem
- **GIVEN** QSO z komentarzem `PSE QSL direct`
- **WHEN** operator eksportuje log
- **THEN** żaden wpis Dziennika nie zawiera tekstu `PSE QSL direct`
