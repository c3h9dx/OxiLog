# Spec Delta

## ADDED Requirements

### Requirement: Nowości na Band Mapie
Podpis spotu na Band Mapie SHALL mieć kolor najmocniejszego oznaczenia nowości tego spotu w oknie Cluster: kraju, pasma, emisji albo SOTA. Czerwony ma pierwszeństwo przed pomarańczowym. Spot bez oznaczeń MUST być rysowany zwykłym kolorem.

#### Scenario: Nowy kraj na skali
- **GIVEN** log bez QSO z Japonią i otwarte okno Band Map na 20M
- **WHEN** cluster przysyła spot JA1ABC na 14 025 kHz
- **THEN** podpis JA1ABC na skali jest czerwony

#### Scenario: Pasmo zrobione, niepotwierdzone
- **GIVEN** log z niepotwierdzonym QSO z Japonią na 20M w CW, okno Band Map na 20M
- **WHEN** cluster przysyła spot JA1ABC na 14 025 kHz w CW
- **THEN** podpis JA1ABC na skali jest pomarańczowy
