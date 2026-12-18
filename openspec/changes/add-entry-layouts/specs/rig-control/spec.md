# Spec Delta

## ADDED Requirements

### Requirement: Nadawanie CW przez radio
Gdy radio jest połączone, a emisja w New QSO to CW, program SHALL wysyłać komunikaty z klawiszy F i ESM do radia jako tekst do nadania telegrafią. Gdy radio nie jest połączone albo emisja nie jest CW, program MUST NOT wysyłać tekstu i MUST pokazać w oknie New QSO, dlaczego komunikat nie został nadany; ESM MUST nadal zapisywać QSO.

#### Scenario: Komunikat CW
- **GIVEN** połączone radio, emisja CW, tryb Run
- **WHEN** użytkownik naciska F1
- **THEN** radio nadaje telegrafią treść komunikatu F1

#### Scenario: Komunikat bez radia
- **GIVEN** brak połączenia z radiem, tryb Run, wpisany znak i odebrana wymiana
- **WHEN** użytkownik naciska Enter
- **THEN** program zapisuje QSO i pokazuje, że komunikat nie został nadany z powodu braku połączenia z radiem

### Requirement: Przerwanie nadawania
Esc w oknie New QSO SHALL przerywać nadawany komunikat CW. Gdy nic nie jest nadawane, Esc MUST działać jak dotąd (czyści pola łączności).

#### Scenario: Przerwanie CQ
- **GIVEN** radio nadaje komunikat F1
- **WHEN** użytkownik naciska Esc
- **THEN** radio przestaje nadawać, a pola łączności pozostają bez zmian

### Requirement: Szybkość CW
Program SHALL pokazywać szybkość CW w układzie Contest i pozwalać ją zmieniać klawiszami PgUp i PgDn o 2 WPM, w zakresie od 10 do 50 WPM, ustawiając ją w radiu. Szybkość MUST być zapamiętana lokalnie.

#### Scenario: Szybciej
- **GIVEN** połączone radio i szybkość 26 WPM
- **WHEN** użytkownik naciska PgUp
- **THEN** okno pokazuje 28 WPM, a radio nadaje kolejne komunikaty z szybkością 28 WPM
