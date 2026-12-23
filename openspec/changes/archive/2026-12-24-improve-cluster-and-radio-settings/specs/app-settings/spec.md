# Zmiana specyfikacji

## ADDED Requirements

### Requirement: Osobne okno Ustawień
W trybie wielookienkowym okno Ustawień SHALL mieć po bokach i na dole taki sam margines treści jak okno dialogowe. Na Windows pasek tytułu MUST NOT mieć działających przycisków minimalizacji i powiększania. Na macOS MUST NOT mieć działającego przycisku minimalizacji, a przycisk powiększania MAY działać. Na Linuksie oba MAY działać. Rozmiar okna MUST dać się zmieniać.

#### Scenario: Pasek tytułu
- **GIVEN** tryb wielookienkowy na Windows
- **WHEN** użytkownik otwiera Ustawienia
- **THEN** okno można zamknąć i zmienić jego rozmiar, ale nie można go zminimalizować ani powiększyć przyciskiem
