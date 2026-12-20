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

### Requirement: Ikona okien programu
Każde okno systemowe OxiLog (główne i dodatkowe) SHALL mieć ikonę programu z `assets/icon.icns`. Ikona MUST być wbudowana w plik wykonywalny, a nie czytana z dysku w czasie działania.

#### Scenario: Okno dodatkowe na Windows
- **WHEN** operator otwiera okno Dziennik na Windows
- **THEN** pasek zadań i tytuł okna pokazują ikonę OxiLog

### Requirement: Ikona w Docku na macOS
Na macOS OxiLog SHALL pokazywać swoją ikonę w Docku, także uruchomiony bez pakietu `.app`. Pakiet `.app` MUST zawierać ikonę z `assets/icon.icns`.

#### Scenario: Uruchomienie z terminala
- **WHEN** operator uruchamia OxiLog poleceniem `cargo run`
- **THEN** Dock pokazuje ikonę OxiLog, a nie ikonę programu z terminala

#### Scenario: Pakiet aplikacji
- **WHEN** operator buduje pakiet poleceniem `cargo packager --release -p oxilog-app`
- **THEN** `OxiLog.app` ma ikonę OxiLog w Finderze i w Docku

### Requirement: Ikona pliku wykonywalnego na Windows
Na Windows plik `oxilog.exe` SHALL zawierać ikonę OxiLog w rozmiarach 16, 32, 48 i 256 px.

#### Scenario: Eksplorator plików
- **WHEN** operator otwiera folder z `oxilog.exe` w Eksploratorze Windows
- **THEN** plik ma ikonę OxiLog

### Requirement: Błąd wczytania ikony
Gdy wbudowanej ikony nie da się odczytać, OxiLog SHALL działać dalej z ikoną domyślną systemu i dodać wpis WARN w Dzienniku programu ze źródłem `app` i przyczyną.

#### Scenario: Uszkodzone dane ikony
- **WHEN** dane ikony nie są poprawnym plikiem PNG
- **THEN** okna otwierają się z ikoną domyślną, a Dziennik ma wpis WARN z przyczyną
