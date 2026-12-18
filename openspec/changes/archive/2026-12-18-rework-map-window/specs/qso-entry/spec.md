# Spec Delta

## ADDED Requirements

### Requirement: Azymut do korespondenta w New QSO
Okno New QSO SHALL pokazywać obok pola lokatora korespondenta azymut (w stopniach, od północy, krótką drogą) od własnej stacji do korespondenta, liczony z tych samych pozycji, które pokazuje okno Mapa. Azymut MUST nadążać za wpisywaniem lokatora; gdy którakolwiek pozycja jest nieznana, azymutu MUST NOT być. Azymut MUST być widoczny niezależnie od tego, czy okno Mapa jest otwarte.

#### Scenario: Wpisanie lokatora
- **GIVEN** aktywny Profil QSO z lokatorem JO90, okno Mapa zamknięte
- **WHEN** użytkownik wpisuje w New QSO lokator korespondenta JO62
- **THEN** obok pola lokatora widać azymut około 300°

#### Scenario: Niepełny lokator
- **GIVEN** aktywny Profil QSO z lokatorem JO90
- **WHEN** użytkownik wpisuje w polu lokatora korespondenta tylko „JO6”
- **THEN** obok pola lokatora nie ma azymutu
