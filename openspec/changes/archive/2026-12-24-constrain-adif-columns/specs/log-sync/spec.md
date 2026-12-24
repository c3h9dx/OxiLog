# Spec Delta

## ADDED Requirements

### Requirement: Stany potwierdzeń w nowych QSO ze slave
Nowe QSO ze slave SHALL mieć na masterze te same stany potwierdzeń LoTW, eQSL i karty QSL co na slave, także zamówione i pomijane. Stan spoza listy MUST przerwać import tak jak inne niepoprawne dane.

#### Scenario: Zamówiona karta na slave
- **GIVEN** na slave nowe QSO z kartą QSL w stanie R
- **WHEN** użytkownik importuje QSO ze slave na masterze
- **THEN** QSO na masterze ma kartę QSL w stanie R

#### Scenario: Nieznany stan
- **WHEN** slave przysyła QSO ze stanem potwierdzenia LoTW X
- **THEN** import kończy się błędem, a log mastera pozostaje bez zmian
