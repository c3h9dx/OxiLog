# Spec Delta

## ADDED Requirements

### Requirement: Definicje zawodów w Dzienniku
OxiLog SHALL przy każdym wczytaniu definicji zawodów (start programu i przejście ze Standard do Contest) dodawać wpis INFO z liczbą poprawnych definicji i ścieżką katalogu osobno dla paczki i katalogu użytkownika: `Contest definitions: 6 from the package (<path>), 2 from the user directory (<path>)`. Gdy pliki użytkownika zastąpiły definicje z paczki, wpis MUST kończyć się ich nazwami: `; replaced: sp-dx`.

#### Scenario: Definicja zastąpiona przez użytkownika
- **GIVEN** paczka z sześcioma definicjami oraz pliki `sp-dx.ron` i `sp9-sprint.ron` w katalogu użytkownika
- **WHEN** program startuje
- **THEN** Dziennik ma wpis INFO z liczbami 6 i 2, ścieżkami obu katalogów i zakończeniem `; replaced: sp-dx`

### Requirement: Pominięte definicje zawodów w Dzienniku
Każdy pominięty plik definicji i każdy katalog definicji, którego nie da się odczytać, SHALL dać wpis WARN o tej samej treści, którą program pokazuje w oknie. Brak katalogu MUST NOT dawać wpisu WARN.

#### Scenario: Pominięty plik definicji
- **GIVEN** w katalogu użytkownika jest plik `bad.ron` z błędem składni
- **WHEN** program wczytuje definicje
- **THEN** Dziennik ma wpis WARN z nazwą `bad.ron` i opisem błędu

#### Scenario: Brak katalogu użytkownika
- **GIVEN** program z paczki i brak katalogu `contests` w katalogu danych
- **WHEN** program startuje
- **THEN** wpis INFO podaje 0 definicji z katalogu użytkownika, a wpisu WARN nie ma
