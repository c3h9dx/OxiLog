# Spec Delta

## ADDED Requirements

### Requirement: Zakresy DXCC i stref w Profilu QSO
Program MUST odmówić zapisu Profilu QSO i wskazać pole, gdy DXCC nie jest liczbą od 0 do 999, strefa CQ od 1 do 40 albo strefa ITU od 1 do 90. Puste pole MUST być dozwolone.

#### Scenario: Strefa CQ spoza zakresu
- **GIVEN** zapisany Profil QSO ze strefą CQ 15
- **WHEN** użytkownik zmienia w nim strefę CQ na 99 i zapisuje
- **THEN** profil pozostaje bez zmian, a program wskazuje strefę CQ

#### Scenario: Puste strefy
- **WHEN** użytkownik zapisuje Profil QSO ze znakiem SP9XYZ bez DXCC i stref
- **THEN** program zapisuje profil
