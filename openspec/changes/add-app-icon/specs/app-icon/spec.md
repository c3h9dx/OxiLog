# Spec Delta

## ADDED Requirements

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
