# Spec Delta

## ADDED Requirements

### Requirement: Zmiana źródła DXCC w Dzienniku
Po przełączeniu aktywnego źródła DXCC HLog SHALL dodać jeden wpis INFO do Dziennika, widoczny również na konsoli. Wpis MUST podać poprzednie i bieżące źródło, tryb pracy oraz niedostępność wybranej listy, jeśli jej brakuje. Odświeżenie kopii tej samej listy MUST NOT zostać odnotowane jako zmiana źródła.

#### Scenario: Przejście ze Standard do Contest
- **GIVEN** aktywne źródło Big CTY
- **WHEN** HLog przechodzi do trybu Contest
- **THEN** Dziennik i konsola pokazują jeden wpis INFO o przełączeniu z Big CTY na CTY

#### Scenario: Odświeżenie kopii bez zmiany trybu
- **GIVEN** tryb Standard z wczytaną listą Big CTY
- **WHEN** w tle pobierane jest nowsze wydanie Big CTY
- **THEN** aktualizacja nie tworzy wpisu o zmianie źródła
