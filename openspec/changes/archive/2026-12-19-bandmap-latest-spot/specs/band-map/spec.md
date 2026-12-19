# Delta specyfikacji

## ADDED Requirements

### Requirement: Jeden podpis na stację i emisję
Dla danego znaku i emisji Band Map SHALL pokazywać tylko najnowszy spot z bieżącego pasma. Starsze spoty tej stacji w tej samej emisji MUST NOT być rysowane, także na innej częstotliwości i także wtedy, gdy najnowszy spot jest poza widocznym zakresem skali. Spoty tej samej stacji w różnych emisjach MUST być rysowane osobno. Lista spotów w oknie Cluster MUST pozostać bez zmian.

#### Scenario: Stacja zmieniła częstotliwość
- **GIVEN** okno Band Map na 20M ze spotem DL1ABC na 14 025,0 kHz w CW
- **WHEN** cluster przysyła nowszy spot DL1ABC na 14 031,0 kHz w CW
- **THEN** skala pokazuje DL1ABC tylko na 14 031,0 kHz, a okno Cluster nadal ma oba spoty

#### Scenario: Ta sama stacja w dwóch emisjach
- **GIVEN** okno Band Map na 20M ze spotem DL1ABC na 14 025,0 kHz w CW
- **WHEN** cluster przysyła spot DL1ABC na 14 250,0 kHz w SSB
- **THEN** skala pokazuje oba spoty DL1ABC, każdy przy swojej częstotliwości

#### Scenario: Najnowszy spot poza widocznym zakresem
- **GIVEN** okno Band Map na 20M o rozpiętości 20 kHz wokół 14 025 kHz ze spotem DL1ABC na 14 025,0 kHz w CW
- **WHEN** cluster przysyła nowszy spot DL1ABC na 14 070,0 kHz w CW, poza widocznym zakresem
- **THEN** skala nie pokazuje DL1ABC na 14 025,0 kHz
