# Spec Delta

## MODIFIED Requirements

### Requirement: Lista krajów DXCC
Program SHALL pobierać CTY i Big CTY z Country Files w tle zgodnie z ustawieniem pobierania danych z internetu, odświeżać każdą listę co 7 dni i przechowywać ich kopie niezależnie. Gdy brakuje poprawnej listy dla bieżącego trybu, funkcje zależne od DXCC MUST informować o niedostępności tej listy, a zapis QSO MUST działać bez automatycznych danych DXCC.

#### Scenario: Pierwsze uruchomienie bez sieci
- **GIVEN** brak lokalnej kopii listy krajów i brak dostępu do internetu
- **WHEN** użytkownik zapisuje QSO z DL1ABC
- **THEN** program zapisuje QSO bez kraju DXCC, a okno DXCC informuje, że lista krajów jest niedostępna

#### Scenario: Uszkodzona aktualizacja Big CTY
- **GIVEN** prawidłowe kopie obu list i włączone pobieranie danych
- **WHEN** pobranie Big CTY się nie powiedzie lub nowe dane są uszkodzone
- **THEN** program nadal może użyć ostatniej poprawnej kopii Big CTY i obsługuje aktualizacje CTY niezależnie

## ADDED Requirements

### Requirement: Źródło DXCC zależne od trybu pracy
HLog SHALL korzystać z Big CTY w trybie Standard i CTY w trybie Contest. Podgląd, zapis automatycznych danych DXCC, uzupełnianie braków i inne bieżące rozpoznania znaku MUST używać źródła odpowiedniego dla aktywnego trybu. Jeden przebieg operacji w tle MUST użyć jednej wybranej listy. Zmiana trybu MUST NOT zmieniać wcześniej zapisanych danych DXCC.

#### Scenario: Ten sam znak rozpoznany w obu trybach
- **GIVEN** kopia CTY rozpoznaje OR4TN jako Belgię po prefiksie, a kopia Big CTY ma pełny znak w Antarktydzie
- **WHEN** operator przegląda znak w Standard, a potem przełącza na Contest
- **THEN** bieżący wynik zmienia się z Antarktydy na Belgię i wcześniej zapisane QSO zachowują swoje dane

#### Scenario: Brak kopii wybranego źródła
- **GIVEN** aplikacja jest offline i ma poprawną kopię CTY oraz brak kopii Big CTY
- **WHEN** operator zapisuje QSO w trybie Standard
- **THEN** zapis kończy się powodzeniem bez automatycznych danych DXCC, a CTY jest dostępna po przejściu do Contest
