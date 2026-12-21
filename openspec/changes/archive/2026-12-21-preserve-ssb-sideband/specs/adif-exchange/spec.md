## MODIFIED Requirements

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

## ADDED Requirements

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
