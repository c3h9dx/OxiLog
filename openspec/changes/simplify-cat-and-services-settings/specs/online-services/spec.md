# Zmiana specyfikacji

## MODIFIED Requirements

### Requirement: Maskowanie haseł i kluczy
Pola haseł i kluczy API w Ustawieniach SHALL pokazywać znaki maskujące zamiast wpisanej wartości. Program MUST NOT pokazywać tych wartości na pasku stanu, w Dzienniku programu ani w komunikatach błędów. Pole MUST NOT mieć stałej informacji o zakresie ochrony hasła.

#### Scenario: Wpisanie hasła
- **WHEN** użytkownik wpisuje hasło w Ustawieniach serwisu
- **THEN** pole pokazuje znaki maskujące, bez ostrzeżenia o ochronie hasła obok
