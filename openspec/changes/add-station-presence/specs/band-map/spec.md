# Spec Delta

## ADDED Requirements

### Requirement: Stanowiska zespołu na skali
Band Map SHALL pokazywać po lewej stronie skali obecne stanowiska zespołu, których częstotliwość leży w bieżącym paśmie: nazwę stanowiska i operatora przy ich częstotliwości, z tymi samymi zasadami rozsuwania podpisów co dla spotów. Własne stanowisko MUST NOT być pokazane po lewej stronie (zaznacza je znacznik mojej częstotliwości).

#### Scenario: Drugie stanowisko na tym samym paśmie
- **GIVEN** włączona obecność, moje radio na 14 025 kHz, stanowisko RUN2 z operatorem SP9XYZ na 14 040 kHz
- **WHEN** użytkownik patrzy na okno Band Map
- **THEN** po lewej stronie skali, na wysokości 14 040 kHz, widać „RUN2 SP9XYZ”

#### Scenario: Stanowisko na innym paśmie
- **GIVEN** stanowisko RUN2 na 7 020 kHz, moje radio na 14 025 kHz
- **WHEN** użytkownik patrzy na okno Band Map
- **THEN** RUN2 nie jest pokazane na skali
