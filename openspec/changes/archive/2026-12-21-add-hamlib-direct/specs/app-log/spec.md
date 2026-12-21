# Spec Delta

## MODIFIED Requirements

### Requirement: Poziom DEBUG
Wpisy DEBUG SHALL powstawać tylko wtedy, gdy program uruchomiono z argumentem `--debug`. Argument MUST działać w dowolnym miejscu wywołania. Pierwszy argument niezaczynający się od `--` MUST pozostać ścieżką logu do otwarcia. Odczyty stanu radia MUST NOT dodawać wpisów, także z `--debug`: przy odstępie odczytu 50 ms byłoby ich 20 na sekundę.

#### Scenario: Uruchomienie z --debug
- **WHEN** operator uruchamia `oxilog log.oxilog --debug` przy włączonych callbookach i wpisuje znak w New QSO
- **THEN** program otwiera `log.oxilog`, a sprawdzenie znaku trafia do dziennika i na konsolę jako wpis DEBUG

#### Scenario: Odczyty radia bez wpisów
- **GIVEN** program uruchomiony z `--debug` i połączone radio
- **WHEN** program odczytuje stan radia
- **THEN** dziennik nie dostaje wpisu o odczycie

#### Scenario: Uruchomienie bez --debug
- **WHEN** operator uruchamia program bez `--debug`
- **THEN** dziennik nie zawiera wpisów DEBUG
