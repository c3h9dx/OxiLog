# Spec Delta

## MODIFIED Requirements

### Requirement: Kategorie Ustawień na kartach
Okno Ustawień SHALL dzielić ustawienia na kategorie przełączane kartami u góry okna. Kategoriami są co najmniej: Profile QSO, Stanowisko, Ogólne; funkcje programu MAY dodawać własne karty (na przykład Radio albo Cluster), które działają tak samo jak pozostałe.

#### Scenario: Przełączenie kategorii
- **GIVEN** otwarte okno Ustawień na karcie Ogólne
- **WHEN** użytkownik wybiera kartę Profile QSO
- **THEN** okno pokazuje zarządzanie Profilami QSO, a karta Profile QSO jest oznaczona jako wybrana

### Requirement: Ustawienia kopii programu przechowywane lokalnie
Wszystkie ustawienia z okna Ustawień poza Profilami QSO (między innymi tryb okien, język interfejsu, nazwa stanowiska, opcja multi-op, pobieranie danych z internetu) oraz ścieżka ostatnio używanego logu SHALL być ustawieniami tej kopii programu. Program MUST przechowywać je lokalnie i MUST NOT zapisywać ich w logu.

#### Scenario: Dwie kopie programu na jednym logu
- **GIVEN** dwie kopie programu pracujące na tym samym logu
- **WHEN** użytkownik zmienia język w pierwszej kopii
- **THEN** w drugiej kopii język pozostaje bez zmian

#### Scenario: Wyłączenie pobierania w jednej kopii
- **GIVEN** dwie kopie programu pracujące na tym samym logu
- **WHEN** użytkownik wyłącza pobieranie danych z internetu w pierwszej kopii
- **THEN** druga kopia nadal pobiera dane
