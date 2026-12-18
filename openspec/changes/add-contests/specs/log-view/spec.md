# Spec Delta

## ADDED Requirements

### Requirement: Last QSO w trybie Contest
W trybie Contest okno Last QSO SHALL pokazywać wyłącznie QSO z wpisaną stacją z aktywnego profilu zawodów.

#### Scenario: QSO spoza zawodów
- **GIVEN** tryb Contest z profilem „CQWW CW 2026”, w logu QSO z DL1ABC z profilu „Dom” i jedno z profilu zawodów
- **WHEN** użytkownik wpisuje DL1ABC w New QSO
- **THEN** Last QSO pokazuje tylko QSO z profilu zawodów

### Requirement: Log w trybie Contest
Po wejściu w tryb Contest okno Log SHALL ustawiać filtr Profilu QSO na profil zawodów i pokazywać kolumny numeru nadanego, numeru odebranego oraz wymiany nadanej i odebranej. Użytkownik MAY zdjąć filtr. Po powrocie do trybu Standard program MUST przywrócić filtry i kolumny sprzed wejścia.

#### Scenario: Filtr po wejściu w zawody
- **GIVEN** log z QSO z profili „Dom” i „CQWW CW 2026”
- **WHEN** użytkownik wchodzi w tryb Contest z profilem „CQWW CW 2026”
- **THEN** okno Log pokazuje tylko QSO z „CQWW CW 2026” z kolumnami numerów i wymiany
