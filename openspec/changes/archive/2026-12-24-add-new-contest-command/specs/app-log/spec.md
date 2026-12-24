# Zmiany specyfikacji: app-log

## MODIFIED Requirements

### Requirement: Definicje zawodów w Dzienniku
OxiLog SHALL przy każdym wczytaniu definicji zawodów (start programu, przejście ze Standard do Contest i otwarcie okna „Nowe zawody”) dodawać wpis INFO z liczbą poprawnych definicji i ścieżką katalogu osobno dla paczki i katalogu użytkownika: `Contest definitions: 6 from the package (<path>), 2 from the user directory (<path>)`. Gdy pliki użytkownika zastąpiły definicje z paczki, wpis MUST kończyć się ich nazwami: `; replaced: spdxcontest`.

#### Scenario: Definicja zastąpiona przez użytkownika
- **GIVEN** paczka z sześcioma definicjami oraz pliki `spdxcontest.ron` i `sp9-sprint.ron` w katalogu użytkownika
- **WHEN** program startuje
- **THEN** Dziennik ma wpis INFO z liczbami 6 i 2, ścieżkami obu katalogów i zakończeniem `; replaced: spdxcontest`

#### Scenario: Wczytanie po poleceniu „Nowe zawody…”
- **GIVEN** otwarty log
- **WHEN** operator otwiera okno „Nowe zawody”
- **THEN** Dziennik ma nowy wpis INFO z liczbami definicji i ścieżkami obu katalogów
