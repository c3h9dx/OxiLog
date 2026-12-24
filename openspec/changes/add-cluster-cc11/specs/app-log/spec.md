# Zmiana specyfikacji

## ADDED Requirements

### Requirement: Polecenia i format spotów clustra w Dzienniku
OxiLog SHALL dodać wpis INFO po wysłaniu serwerowi poleceń po zalogowaniu, z nazwą serwera i liczbą poleceń, np. `Sent 2 login commands to cluster GB7DJK (gb7djk.dxcluster.net:7300)`. Wpis MUST NOT zawierać treści poleceń, bo mogą zawierać hasło. Pierwsze rozpoznanie i każda zmiana formatu spotów w połączeniu MUST być wpisem DEBUG z nazwą serwera i formatem.

#### Scenario: Wysłane polecenia
- **GIVEN** serwer z polem `set/ve7cc\nsh/dx 5`
- **WHEN** program łączy się z nim i wysyła polecenia
- **THEN** Dziennik ma jeden wpis INFO z nazwą serwera i liczbą 2, bez tekstu `set/ve7cc`

#### Scenario: Puste pole
- **GIVEN** serwer z pustym polem poleceń
- **WHEN** program łączy się z nim
- **THEN** Dziennik nie ma wpisu o wysłanych poleceniach

#### Scenario: Rozpoznany format
- **GIVEN** Dziennik z wpisami DEBUG
- **WHEN** serwer przysyła trzy spoty CC11 z rzędu
- **THEN** Dziennik ma jeden wpis DEBUG o formacie CC11 tego serwera
