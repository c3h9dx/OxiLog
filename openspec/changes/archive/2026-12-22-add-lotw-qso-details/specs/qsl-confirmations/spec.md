## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Raport z importu
Po imporcie program SHALL pokazać liczbę rekordów w pliku, liczbę potwierdzonych QSO, liczbę rekordów już wcześniej potwierdzonych i listę rekordów bez pasującego QSO, a przy imporcie LoTW także liczbę QSO ze zmienionymi danymi korespondenta. Import MUST NOT tworzyć nowych QSO ani zmieniać pól innych niż potwierdzenie danego rodzaju i dane korespondenta z potwierdzeń LoTW. Zmiana danych korespondenta MUST NOT zmieniać stanów wysłania do serwisów.

#### Scenario: Rekord bez pasującego QSO
- **GIVEN** plik eQSL z potwierdzeniem od OK1XYZ, którego nie ma w logu
- **WHEN** użytkownik importuje plik
- **THEN** raport pokazuje OK1XYZ na liście rekordów bez pasującego QSO, a log nie zmienia się

#### Scenario: Dane z LoTW w raporcie
- **GIVEN** dwa niepotwierdzone QSO bez lokatora, oba ze stanem Club Log „wysłane”
- **WHEN** użytkownik importuje plik LoTW z potwierdzeniami obu QSO, z których jedno ma `GRIDSQUARE` FK93
- **THEN** raport pokazuje 2 potwierdzone QSO i 1 QSO ze zmienionymi danymi korespondenta, a oba QSO mają nadal stan Club Log „wysłane”
