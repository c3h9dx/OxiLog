# Spec Delta

## ADDED Requirements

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
