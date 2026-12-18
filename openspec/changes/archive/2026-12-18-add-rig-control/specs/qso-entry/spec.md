# Spec Delta

## ADDED Requirements

### Requirement: Pasmo z częstotliwości
Gdy użytkownik wpisze w New QSO częstotliwość leżącą w jednym z pasm krótkofalarskich, program SHALL ustawić pole pasma na to pasmo. Częstotliwość poza pasmami MUST zostawić pole pasma bez zmian.

#### Scenario: Wpis częstotliwości
- **GIVEN** puste pole pasma
- **WHEN** użytkownik wpisuje częstotliwość 7012,5 kHz
- **THEN** pole pasma pokazuje 40M

#### Scenario: Częstotliwość innego pasma niż wpisane
- **GIVEN** pole pasma 20M
- **WHEN** użytkownik wpisuje częstotliwość 3525 kHz
- **THEN** pole pasma pokazuje 80M
