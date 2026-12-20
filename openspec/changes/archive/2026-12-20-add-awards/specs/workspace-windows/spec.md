# Spec Delta

## MODIFIED Requirements

### Requirement: Pierwszy układ trybu Contest
Gdy dla trybu Contest w bieżącym trybie okien nie ma zapisanego układu, program SHALL przyjąć kopię bieżącego układu Standard. Okna Ustawień, Edycji QSO, Dziennika i Dyplomów MUST zachować stan otwarcia przy zmianie trybu pracy.

#### Scenario: Pierwsze wejście w tryb Contest
- **GIVEN** brak zapisanego układu Contest
- **WHEN** operator pierwszy raz przechodzi w tryb Contest
- **THEN** okna pozostają takie jak w trybie Standard, a późniejsze zmiany zapisują się już tylko w układzie Contest

#### Scenario: Okna niezależne od trybu pracy
- **GIVEN** otwarte okno Dziennik
- **WHEN** operator przechodzi w tryb Contest albo z niego wychodzi
- **THEN** okno Dziennik pozostaje otwarte

#### Scenario: Dyplomy niezależne od trybu pracy
- **GIVEN** otwarte okno Dyplomy
- **WHEN** operator przechodzi w tryb Contest albo z niego wychodzi
- **THEN** okno Dyplomy pozostaje otwarte
