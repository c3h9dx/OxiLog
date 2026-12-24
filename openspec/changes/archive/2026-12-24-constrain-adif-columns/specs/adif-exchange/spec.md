# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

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
