## ADDED Requirements

### Requirement: Język wpisów Dziennika
Wpis, który trafia tylko do Dziennika, SHALL mieć treść po angielsku, taką samą przy każdym języku interfejsu. Treść MUST NOT pochodzić z tłumaczeń interfejsu. Wpis z komunikatem pokazanym także na pasku stanu albo w oknie MUST mieć treść tego komunikatu w języku interfejsu.

#### Scenario: Start programu przy polskim interfejsie
- **GIVEN** wybrany język polski
- **WHEN** operator uruchamia OxiLog
- **THEN** Dziennik ma wpis INFO po angielsku z wersją programu, katalogiem danych i trybem pracy, taki sam jak przy interfejsie angielskim

#### Scenario: Utrata połączenia z clusterem
- **GIVEN** wybrany język polski i połączenie z serwerem clustera
- **WHEN** serwer zamyka połączenie
- **THEN** Dziennik ma wpis WARN po angielsku z nazwą serwera

#### Scenario: Błąd zapisu QSO
- **GIVEN** wybrany język polski
- **WHEN** zapis QSO kończy się błędem
- **THEN** pasek stanu pokazuje błąd po polsku, a Dziennik ma wpis ERROR z tą samą polską treścią

### Requirement: Przyczyny błędów we wpisach Dziennika
Przyczyna błędu we wpisie, który trafia tylko do Dziennika (np. nieudane pobranie danych albo nieudane sprawdzenie znaku w callbooku), SHALL być opisana po angielsku. Tekst błędu podany przez serwer albo bibliotekę MAY zostać we wpisie bez zmian.

#### Scenario: Przekroczony czas callbooka
- **GIVEN** wybrany język polski i włączony HamQTH
- **WHEN** zapytanie do HamQTH przekracza limit czasu
- **THEN** Dziennik ma wpis WARN po angielsku z nazwą HamQTH, znakiem i przyczyną po angielsku
