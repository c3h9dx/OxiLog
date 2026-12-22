# Spec Delta

## ADDED Requirements

### Requirement: Propagacja, satelita i lokatory graniczne z LoTW
`PROP_MODE`, `SAT_NAME` i `VUCC_GRIDS` z potwierdzenia LoTW należą do danych korespondenta z LoTW i SHALL trafić do QSO tylko wtedy, gdy to pole QSO jest puste. `SAT_NAME` MUST trafić tylko do QSO, którego propagacja po imporcie to SAT. Niepoprawną wartość program MUST pominąć.

#### Scenario: Propagacja i satelita z LoTW
- **GIVEN** QSO z DL1ABC na 2M bez propagacji i satelity
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `PROP_MODE` SAT i `SAT_NAME` RS-44
- **THEN** QSO ma propagację SAT i satelitę RS-44

#### Scenario: Wpisana propagacja zostaje
- **GIVEN** QSO na 6M z propagacją ES
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `PROP_MODE` F2
- **THEN** QSO ma nadal propagację ES

### Requirement: Zgodność lokatorów uzupełnianych z LoTW
Import potwierdzeń LoTW MUST NOT wpisać do QSO lokatorów granicznych, które nie zawierają lokatora QSO, ani lokatora, który nie należy do lokatorów granicznych QSO.

#### Scenario: Lokatory graniczne z LoTW
- **GIVEN** QSO na 2M z lokatorem JO90ab bez lokatorów granicznych
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `VUCC_GRIDS` JO90,JO91
- **THEN** QSO ma lokatory graniczne JO90,JO91 i nadal lokator JO90ab

#### Scenario: Lokatory graniczne niezgodne z QSO
- **GIVEN** QSO na 2M z lokatorem JO80 bez lokatorów granicznych
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `VUCC_GRIDS` JO90,JO91
- **THEN** QSO ma nadal lokator JO80 i nie ma lokatorów granicznych

#### Scenario: Lokator spoza lokatorów granicznych QSO
- **GIVEN** QSO na 2M z lokatorami granicznymi JO90,JO91 i bez lokatora
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `GRIDSQUARE` JO80
- **THEN** QSO nadal nie ma lokatora, a lokatory graniczne to JO90,JO91

### Requirement: Pola bez wpływu na stan Club Log
Propagacja, nazwa satelity, pasmo i częstotliwość odbioru oraz lokatory graniczne nie trafiają do Club Log i nie są polami łączności w rozumieniu stanu wysłania. Ich zmiana w Edycji QSO MUST NOT zmieniać stanu Club Log.

#### Scenario: Zmiana propagacji po wysłaniu
- **GIVEN** QSO ze stanem Club Log „wysłane”
- **WHEN** użytkownik zmienia w Edycji QSO propagację na SAT i zapisuje QSO
- **THEN** stan Club Log pozostaje „wysłane”

### Requirement: Ostrzeżenie o lokatorze niezgodnym z LoTW
Gdy po imporcie potwierdzenia LoTW QSO z kategorii VUCC ma lokator, którego pierwszych czterech znaków nie ma wśród lokatorów tego potwierdzenia, OxiLog SHALL dodać wpis WARN ze znakiem korespondenta, czasem QSO i lokatorami z logu i z LoTW, np. `LoTW: DL1ABC 2026-11-10 22:15 UTC: grid JO91 in the log, JO90 in LoTW`. Lokator QSO MUST NOT się zmienić. Rekord bez lokatora i QSO spoza kategorii VUCC MUST NOT dawać wpisu.

#### Scenario: Inny lokator w LoTW
- **GIVEN** QSO z DL1ABC z 2026-11-10 22:15 UTC na 2M z lokatorem JO91
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `GRIDSQUARE` JO90
- **THEN** Dziennik ma wpis WARN `LoTW: DL1ABC 2026-11-10 22:15 UTC: grid JO91 in the log, JO90 in LoTW`, a QSO ma nadal lokator JO91

#### Scenario: Dokładniejszy lokator w logu
- **GIVEN** QSO na 2M z lokatorem JO90ab
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `GRIDSQUARE` JO90
- **THEN** Dziennik nie ma wpisu WARN o lokatorze tego QSO

#### Scenario: Niezgodny lokator na KF
- **GIVEN** QSO na 20M z lokatorem JO91
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `GRIDSQUARE` JO90
- **THEN** Dziennik nie ma wpisu WARN o lokatorze tego QSO
