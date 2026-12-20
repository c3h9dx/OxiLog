# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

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
