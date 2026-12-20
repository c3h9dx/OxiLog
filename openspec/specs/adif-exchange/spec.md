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
Import SHALL dodawać do otwartego logu QSO z rekordów wybranego pliku `.adi`. Przed importem użytkownik MUST wybrać Profil QSO; każde zaimportowane QSO należy do tego Profilu, a pola stacji obecne w rekordzie MUST być w tym QSO nadpisaniami wartości Profilu. Operatorem QSO MUST być wartość pola `OPERATOR` rekordu, a gdy go brak, QSO MUST być bez operatora. Czas QSO MUST pochodzić z `QSO_DATE` i `TIME_ON` (UTC).

#### Scenario: Import z danymi stacji
- **GIVEN** Profil QSO „Dom” z lokatorem stacji JO82
- **WHEN** użytkownik importuje z Profilem „Dom” rekord z `CALL` DL1ABC, `QSO_DATE` 20240501, `TIME_ON` 1830, `BAND` 20m, `MODE` CW i `MY_GRIDSQUARE` JO90
- **THEN** w logu jest QSO z DL1ABC 2024-05-01 18:30 UTC na 20M w CW, w Profilu „Dom”, z lokatorem stacji JO90 oznaczonym jako nadpisany

#### Scenario: Operator z pliku
- **GIVEN** rekord z polem `OPERATOR` SP9ABC
- **WHEN** użytkownik importuje plik
- **THEN** QSO ma operatora SP9ABC niezależnie od operatora bieżącej sesji

### Requirement: Odwzorowanie pól ADIF
Import SHALL przyjmować pola ADIF odpowiadające polom QSO: znak, czas, częstotliwość (`FREQ` w MHz), pasmo, emisję, raporty, lokator korespondenta, referencje SOTA, POTA, WWFF, IOTA, operatora, pola stacji, potwierdzenia oraz stany wysłania do LoTW, eQSL i Club Log. Emisję MUST wyznaczać `SUBMODE`, gdy jest podany (np. `MODE` MFSK z `SUBMODE` FT4 to FT4), a `USB` i `LSB` MUST być zapisywane jako SSB. Gdy rekord nie ma pasma, pasmo MUST wynikać z częstotliwości.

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
- **GIVEN** plik, którego rekordy mają pola `COMMENT` i `QSL_VIA`
- **WHEN** użytkownik importuje plik
- **THEN** raport wymienia `COMMENT` i `QSL_VIA` jako pola zachowane w QSO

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
Eksport logu, do którego zaimportowano plik ADIF, SHALL zawierać wszystkie pola tego pliku z wartościami równymi pierwotnym, z wyjątkiem zapisu częstotliwości, pasma, emisji i czasu, które MUST mieć to samo znaczenie w zapisie kanonicznym ADIF. Czas `TIME_ON` MUST być zapisywany zawsze z sekundami (`HHMMSS`), także gdy w pliku miał postać `HHMM`.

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
