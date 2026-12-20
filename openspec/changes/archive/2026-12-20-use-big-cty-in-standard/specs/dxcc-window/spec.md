# Spec Delta

## ADDED Requirements

### Requirement: Aktywna lista Country Files w oknie DXCC
Okno DXCC SHALL pokazywać nazwę źródła odpowiedniego dla aktywnego trybu pracy. Zmiana trybu MUST automatycznie odświeżyć nazwę i bieżący wynik. Etykieta MUST pozostawać widoczna przy pustym znaku i braku dopasowania, a przy braku listy MUST wskazywać niedostępność tego źródła.

#### Scenario: Źródło widoczne po zmianie trybu
- **GIVEN** otwarte okno DXCC w trybie Standard i obie listy są dostępne
- **WHEN** operator przełącza na Contest
- **THEN** etykieta zmienia się z Big CTY na CTY, a wynik dla wpisanego znaku jest obliczany z CTY bez ręcznego odświeżenia

#### Scenario: Brak Big CTY
- **GIVEN** aktywny tryb Standard i brak poprawnej kopii Big CTY
- **WHEN** operator otwiera okno DXCC
- **THEN** okno wskazuje Big CTY jako niedostępne źródło dla bieżącego trybu
