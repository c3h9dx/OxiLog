## MODIFIED Requirements

### Requirement: Tworzenie logu z wyborem backendu
Program SHALL pozwalać utworzyć nowy log i przy jego tworzeniu wymagać wyboru backendu. Dla backendu SQLite aplikacja MUST proponować plik `log.oxilog`.

#### Scenario: Utworzenie logu SQLite
- **WHEN** użytkownik tworzy nowy log i wybiera backend SQLite
- **THEN** program tworzy pusty log w wybranym pliku bazy SQLite i otwiera go do pracy

#### Scenario: Backend nie jest wybierany domyślnie bez wiedzy użytkownika
- **WHEN** użytkownik tworzy nowy log
- **THEN** program pokazuje wybór backendu, zanim log zostanie utworzony

### Requirement: Otwieranie ostatnio używanego logu przy starcie
Przy uruchomieniu program SHALL otworzyć log, z którym ta kopia programu pracowała ostatnio. Jeśli tego logu nie da się otworzyć albo żaden log nie był jeszcze używany, program MUST pokazać ekran wyboru logu z informacją o przyczynie.

#### Scenario: Start z ostatnim logiem
- **GIVEN** ostatnio używany log zawody.oxilog
- **WHEN** użytkownik uruchamia program
- **THEN** program otwiera zawody.oxilog bez dodatkowych pytań

#### Scenario: Ostatni log usunięty z dysku
- **GIVEN** ostatnio używany log, którego plik został usunięty
- **WHEN** użytkownik uruchamia program
- **THEN** program pokazuje ekran wyboru logu z informacją, że ostatniego logu nie znaleziono

#### Scenario: Log wskazany przy uruchomieniu
- **GIVEN** ostatnio używany log zawody.oxilog
- **WHEN** użytkownik uruchamia program z plikiem codzienny.oxilog (np. przez otwarcie pliku z systemu)
- **THEN** program otwiera codzienny.oxilog i zapamiętuje go jako ostatnio używany
