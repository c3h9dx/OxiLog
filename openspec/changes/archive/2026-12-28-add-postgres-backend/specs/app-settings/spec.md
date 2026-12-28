# Spec Delta

## MODIFIED Requirements

### Requirement: Ustawienia kopii programu przechowywane lokalnie
Wszystkie ustawienia z okna Ustawień poza Profilami QSO (między innymi tryb okien, język interfejsu, nazwa stanowiska, opcja multi-op, łączenie z internetem, ustawienia i dane logowania serwisów internetowych), układ okien, ostatnio używany log (ścieżka pliku albo dane połączenia z bazą) i ostatnio aktywny Profil QSO każdego logu SHALL być ustawieniami tej kopii programu. Program MUST przechowywać je lokalnie i MUST NOT zapisywać ich w logu.

#### Scenario: Dwie kopie programu na jednym logu
- **GIVEN** dwie kopie programu pracujące na tym samym logu
- **WHEN** użytkownik zmienia język w pierwszej kopii
- **THEN** w drugiej kopii język pozostaje bez zmian

#### Scenario: Wyłączenie pobierania w jednej kopii
- **GIVEN** dwie kopie programu pracujące na tym samym logu
- **WHEN** użytkownik wyłącza łączenie z internetem w pierwszej kopii
- **THEN** druga kopia nadal pobiera dane

#### Scenario: Różne profile w dwóch kopiach
- **GIVEN** dwie kopie programu pracujące na tym samym logu
- **WHEN** w pierwszej kopii użytkownik wybiera Profil QSO „RUN”, a w drugiej „MULT”, i obie kopie są uruchamiane ponownie
- **THEN** pierwsza kopia ma aktywny „RUN”, a druga „MULT”

## ADDED Requirements

### Requirement: Zapamiętane połączenie z bazą logu
Po udanym otwarciu albo utworzeniu logu PostgreSQL program SHALL zapamiętać dane połączenia, a hasło MUST zapisać w postaci zaszyfrowanej, jak hasła serwisów. Nieudane połączenie MUST NOT zmieniać zapamiętanych danych. Otwarcie logu z pliku MUST NOT usuwać zapamiętanego połączenia.

#### Scenario: Hasło w pliku ustawień
- **GIVEN** otwarty log PostgreSQL z hasłem
- **WHEN** użytkownik otwiera plik ustawień edytorem tekstu
- **THEN** serwer, baza i użytkownik są zapisane jawnie, a hasło w postaci zaszyfrowanej

#### Scenario: Hasła nie da się odczytać
- **GIVEN** ostatnio używany log PostgreSQL i hasło, którego program nie może odszyfrować
- **WHEN** użytkownik uruchamia program
- **THEN** program nie łączy się, a ekran wyboru logu prosi o ponowne wpisanie hasła

#### Scenario: Nieudana próba innego połączenia
- **GIVEN** zapamiętane połączenie z bazą `sp9abc_dom`
- **WHEN** użytkownik próbuje bez powodzenia połączyć się z bazą `test`
- **THEN** zapamiętane pozostaje połączenie z `sp9abc_dom`
