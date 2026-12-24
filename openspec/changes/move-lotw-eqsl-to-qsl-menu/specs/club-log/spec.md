# Zmiany specyfikacji

## MODIFIED Requirements

### Requirement: Konto Club Log
Karta Serwisy w Ustawieniach SHALL mieć sekcję Club Log z przełącznikiem i tokenem API. Token jest sekretem. Gdy brakuje tokenu, polecenia Club Log MUST być niedostępne, a sekcja SHALL wskazać brakujący token. Program MUST NOT prosić o hasło konta Club Log ani o znak logu.

#### Scenario: Brak tokenu
- **GIVEN** włączony Club Log bez tokenu
- **WHEN** użytkownik otwiera menu Synchronizacja
- **THEN** polecenie „Wyślij oczekujące do Club Log” jest niedostępne, a sekcja Club Log wskazuje brak tokenu
