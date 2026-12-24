# Zmiany specyfikacji

## MODIFIED Requirements

### Requirement: Zasięg i trwałość czyszczenia
Czyszczenie z menu Band Mapy SHALL dotyczyć tylko jej: okno Cluster i pozostałe okna MUST nadal korzystać ze wszystkich spotów. Wyczyszczona stacja MUST wrócić na skalę po otrzymaniu jej spotu nowszego niż wyczyszczony. Ten sam spot przysłany ponownie ani starszy spot tej stacji w tej samej emisji i paśmie MUST NOT przywracać jej na skalę, dopóki operator nie wyczyści spotów w oknie Cluster.

#### Scenario: Okno Cluster po czyszczeniu
- **GIVEN** spot DL1ABC widoczny w oknie Cluster i na Band Mapie
- **WHEN** operator wybiera „Wyczyść wszystkie pasma”
- **THEN** DL1ABC znika ze skali, a w oknie Cluster zostaje

#### Scenario: Nowy spot wyczyszczonej stacji
- **GIVEN** wyczyszczony spot DL1ABC z 12:34 UTC na 14 025,0 kHz w CW
- **WHEN** cluster przysyła spot DL1ABC z 12:50 UTC na 14 025,0 kHz w CW
- **THEN** DL1ABC wraca na skalę

#### Scenario: Ten sam spot z drugiego serwera
- **GIVEN** wyczyszczony spot DL1ABC odebrany z serwera SOTA
- **WHEN** serwer GB7DJK przysyła ten sam spot
- **THEN** DL1ABC nie wraca na skalę

#### Scenario: Starszy spot po czyszczeniu
- **GIVEN** wyczyszczony spot DL1ABC z 12:34 UTC na 14 031,0 kHz w CW
- **WHEN** odpowiedź na `sh/dx` przynosi spot DL1ABC z 12:20 UTC na 14 025,0 kHz w CW
- **THEN** skala nie pokazuje DL1ABC, a okno Cluster ma oba spoty

#### Scenario: Czyszczenie spotów w oknie Cluster
- **GIVEN** spot DL1ABC wyczyszczony z Band Mapy, a potem usunięty poleceniem „Wyczyść wszystkie spoty” w oknie Cluster
- **WHEN** odpowiedź na `sh/dx` przynosi ten sam spot DL1ABC
- **THEN** DL1ABC jest w oknie Cluster i na skali Band Mapy
