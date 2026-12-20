# app-icon Specification

## Purpose

Określa wygląd ikony OxiLog: wzór grafiki widoczny w systemie, w Docku, w pliku wykonywalnym i w oknach programu.

## Requirements

### Requirement: Wzór ikony aplikacji

Ikona aplikacji SHALL przedstawiać grafikę z `assets/ksiezyc-qsl-koral.icns`. Ten wzór MUST być widoczny w Finderze i Docku macOS, w zasobie pliku EXE na Windows oraz w ikonach okien na platformach, które je wyświetlają.

#### Scenario: Ikona przed uruchomieniem i po uruchomieniu

- **WHEN** operator ogląda pakiet aplikacji w Finderze, a następnie uruchamia program
- **THEN** pakiet i działająca aplikacja w Docku mają ikonę Księżyc QSL Koral

#### Scenario: Spójne warianty na Windows i Linuksie

- **WHEN** system wyświetla ikonę okna programu lub Eksplorator Windows wyświetla ikonę pliku EXE
- **THEN** widoczny jest wzór Księżyc QSL Koral w rozmiarze właściwym dla tego miejsca
