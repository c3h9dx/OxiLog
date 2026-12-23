# Spec Delta

## ADDED Requirements

### Requirement: Plik ustawień w Dzienniku
Przy starcie OxiLog SHALL dodać jeden wpis z pełną ścieżką pliku ustawień: INFO, gdy odczytał z niego ustawienia, INFO o użyciu ustawień domyślnych, gdy pliku nie ma, albo WARN z przyczyną i użyciem ustawień domyślnych, gdy pliku nie da się odczytać. Przyczyną błędu składni MUST być wiersz i kolumna. Wpis MUST NOT zawierać treści pliku. Gdy system nie podaje katalogu danych, wpis WARN SHALL podać to zamiast ścieżki.

#### Scenario: Zapisane ustawienia
- **GIVEN** poprawny plik `settings.ron` w katalogu danych programu
- **WHEN** operator uruchamia OxiLog
- **THEN** Dziennik i konsola mają jeden wpis INFO `Settings read from <path>` z pełną ścieżką tego pliku

#### Scenario: Pierwsze uruchomienie
- **GIVEN** brak pliku `settings.ron`
- **WHEN** operator uruchamia OxiLog
- **THEN** Dziennik ma wpis INFO `Settings file <path> not found: using default settings`

#### Scenario: Błąd składni
- **GIVEN** plik `settings.ron` z błędem w wierszu 12 i hasłem do serwisu
- **WHEN** operator uruchamia OxiLog
- **THEN** Dziennik ma wpis WARN ze ścieżką pliku, wierszem 12 i informacją o ustawieniach domyślnych, a hasła w nim nie ma

#### Scenario: Brak praw do pliku
- **GIVEN** plik `settings.ron`, którego program nie ma prawa czytać
- **WHEN** operator uruchamia OxiLog
- **THEN** Dziennik ma wpis WARN ze ścieżką pliku, przyczyną podaną przez system i informacją o ustawieniach domyślnych
