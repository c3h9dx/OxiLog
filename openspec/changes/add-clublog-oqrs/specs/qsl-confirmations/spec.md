# Spec Delta

## MODIFIED Requirements

### Requirement: Edycja potwierdzeń
W Edycji QSO użytkownik SHALL móc oznaczyć potwierdzenie LoTW i eQSL jako otrzymane albo nieotrzymane, a kartę QSL jako nieotrzymaną, zamówioną, otrzymaną albo pomijaną. Data otrzymania MUST być dostępna tylko przy potwierdzeniu otrzymanym. Oznaczenie jako otrzymane bez podanej daty MUST zapisać bieżącą datę UTC.

#### Scenario: Otrzymana karta QSL
- **GIVEN** QSO bez potwierdzeń
- **WHEN** użytkownik ustawia w Edycji QSO kartę QSL jako otrzymaną i zapisuje QSO
- **THEN** QSO ma potwierdzenie kartą z dzisiejszą datą

#### Scenario: Karta zamówiona ręcznie
- **GIVEN** QSO z kartą nieotrzymaną
- **WHEN** użytkownik ustawia w Edycji QSO kartę jako zamówioną i zapisuje QSO, a potem eksportuje log
- **THEN** rekord ma `QSL_RCVD` R bez `QSLRDATE`

#### Scenario: Zamówiona karta przyszła
- **GIVEN** QSO z kartą zamówioną
- **WHEN** użytkownik ustawia w Edycji QSO kartę jako otrzymaną bez daty i zapisuje QSO
- **THEN** QSO ma potwierdzenie kartą z dzisiejszą datą

### Requirement: Potwierdzenie zamówione i pomijane
Potwierdzenie nieotrzymane SHALL zachowywać stan ADIF: N (brak), R (zamówione) albo I (pomijane). Stany R i I MUST NOT liczyć się jako potwierdzenie QSO. Edycja QSO MUST NOT zmieniać stanu, którego użytkownik nie zmienił. Oznaczenie jako otrzymane oraz potwierdzenie z LoTW albo eQSL MUST zastąpić R i I, a cofnięcie otrzymanego MUST zapisać N albo, dla karty QSL, stan wybrany przez użytkownika.

#### Scenario: Zamówiona karta w dyplomach
- **GIVEN** jedyne QSO z krajem DXCC, z zaimportowanym `QSL_RCVD` R
- **WHEN** użytkownik otwiera okno DXCC
- **THEN** kraj jest zrobiony, ale niepotwierdzony

#### Scenario: Edycja innego pola
- **GIVEN** QSO z zaimportowanym `QSL_RCVD` R
- **WHEN** użytkownik zmienia w Edycji QSO imię korespondenta i zapisuje QSO, a potem eksportuje log
- **THEN** Edycja QSO pokazuje kartę „zamówiona”, a rekord ma nadal `QSL_RCVD` R

#### Scenario: Potwierdzenie z LoTW
- **GIVEN** QSO z zaimportowanym `LOTW_QSL_RCVD` R
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO
- **THEN** QSO ma otrzymane potwierdzenie LoTW z datą z LoTW

#### Scenario: Cofnięcie potwierdzenia
- **GIVEN** QSO z otrzymaną kartą QSL
- **WHEN** użytkownik ustawia w Edycji QSO kartę jako nieotrzymaną i zapisuje QSO
- **THEN** QSO ma kartę nieotrzymaną, w stanie N, bez daty
