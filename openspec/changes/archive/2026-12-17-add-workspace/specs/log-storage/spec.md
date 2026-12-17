# Spec Delta

## ADDED Requirements

### Requirement: Otwieranie ostatnio używanego logu przy starcie
Przy uruchomieniu program SHALL otworzyć log, z którym ta kopia programu pracowała ostatnio. Jeśli tego logu nie da się otworzyć albo żaden log nie był jeszcze używany, program MUST pokazać ekran wyboru logu z informacją o przyczynie.

#### Scenario: Start z ostatnim logiem
- **GIVEN** ostatnio używany log zawody.hlog
- **WHEN** użytkownik uruchamia program
- **THEN** program otwiera zawody.hlog bez dodatkowych pytań

#### Scenario: Ostatni log usunięty z dysku
- **GIVEN** ostatnio używany log, którego plik został usunięty
- **WHEN** użytkownik uruchamia program
- **THEN** program pokazuje ekran wyboru logu z informacją, że ostatniego logu nie znaleziono

#### Scenario: Log wskazany przy uruchomieniu
- **GIVEN** ostatnio używany log zawody.hlog
- **WHEN** użytkownik uruchamia program z plikiem codzienny.hlog (np. przez otwarcie pliku z systemu)
- **THEN** program otwiera codzienny.hlog i zapamiętuje go jako ostatnio używany
