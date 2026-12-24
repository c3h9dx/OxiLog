# Zmiana specyfikacji

## ADDED Requirements

### Requirement: Żądany format spotów w Dzienniku
OxiLog SHALL dodać osobny wpis INFO po wysłaniu serwerowi polecenia włączającego format spotów, z formatem i nazwą serwera, np. `Requested CC11 spots from cluster GB7DJK (gb7djk.dxcluster.net:7300)`.

#### Scenario: Wybrany JSON
- **GIVEN** serwer z formatem JSON
- **WHEN** program łączy się z nim i wysyła polecenie włączające format
- **THEN** Dziennik ma wpis INFO o żądaniu JSON z nazwą serwera

## MODIFIED Requirements

### Requirement: Polecenia i format spotów clustra w Dzienniku
OxiLog SHALL dodać wpis INFO po wysłaniu poleceń z pola „Polecenia po zalogowaniu”, z nazwą serwera i ich liczbą, np. `Sent 1 login command to cluster GB7DJK (gb7djk.dxcluster.net:7300)`. Wpis MUST NOT zawierać treści poleceń z pola, bo mogą zawierać hasło. Pierwsze rozpoznanie i każda zmiana formatu spotów w połączeniu MUST być wpisem DEBUG z nazwą serwera i formatem: `plain text`, `CC11` albo `JSON`.

#### Scenario: Wysłane polecenia
- **GIVEN** serwer z formatem CC11 i polem `sh/dx 5\nsh/wwv`
- **WHEN** program łączy się z nim i wysyła polecenia
- **THEN** Dziennik ma wpis INFO o żądaniu CC11 oraz jeden wpis INFO z nazwą serwera i liczbą 2, bez tekstu `sh/wwv`

#### Scenario: Puste pole
- **GIVEN** serwer z formatem DX i pustym polem poleceń
- **WHEN** program łączy się z nim
- **THEN** Dziennik nie ma wpisu o żądanym formacie ani o wysłanych poleceniach

#### Scenario: Rozpoznany format
- **GIVEN** Dziennik z wpisami DEBUG
- **WHEN** serwer przysyła trzy spoty JSON z rzędu
- **THEN** Dziennik ma jeden wpis DEBUG o formacie JSON tego serwera
