# Spec Delta

## ADDED Requirements

### Requirement: Wymiana w zawodach
QSO SHALL móc zawierać nadaną i odebraną wymianę jako dowolny tekst (na przykład numer, strefę, lokator albo skrót województwa). Pola są opcjonalne. QSO zapisane w układzie Contest MUST mieć nadaną wymianę z pola nadawanej wymiany i odebraną z pola odebranej wymiany.

#### Scenario: Zapis wymiany
- **GIVEN** układ Contest, nadawana wymiana KN09
- **WHEN** użytkownik zapisuje QSO z DL1ABC z odebraną wymianą JO62
- **THEN** QSO ma nadaną wymianę KN09 i odebraną JO62
