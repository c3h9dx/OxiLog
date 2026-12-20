# Spec Delta

## ADDED Requirements

### Requirement: Karta Serwisy
Okno Ustawień SHALL mieć kartę „Serwisy” z sekcją dla każdego serwisu internetowego obsługiwanego przez program. Pola haseł i kluczy na tej karcie podlegają zasadom maskowania i szyfrowania serwisów internetowych. Karta MUST działać bez otwartego logu.

#### Scenario: Karta bez otwartego logu
- **GIVEN** żaden log nie jest otwarty
- **WHEN** użytkownik wybiera w Ustawieniach kartę Serwisy
- **THEN** karta pokazuje sekcje serwisów, a zmiany są zapisywane od razu
