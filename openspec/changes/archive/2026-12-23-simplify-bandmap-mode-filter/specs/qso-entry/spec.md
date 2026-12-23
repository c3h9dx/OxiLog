# Spec Delta

## MODIFIED Requirements

### Requirement: Emisja z New QSO w filtrze Band Mapy
Wybór emisji z listy w układzie Contest SHALL ustawiać w filtrze emisji Band Mapy jej grupę (CW, DIGI albo PHONE), także przy zamkniętym oknie Band Map i przy ponownym wyborze tej samej emisji. Zmiana emisji przez radio, spot albo wejście w zawody MUST NOT zmieniać filtra.

#### Scenario: Wybór emisji
- **GIVEN** aktywne zawody SP DX, filtr Band Mapy „Wszystkie emisje”, na skali spoty w CW i SSB
- **WHEN** operator wybiera w New QSO emisję CW
- **THEN** filtr Band Mapy pokazuje CW, a spoty w SSB znikają ze skali

#### Scenario: Wybór wstęgi
- **GIVEN** aktywne zawody SP DX i filtr „Wszystkie emisje”
- **WHEN** operator wybiera w New QSO emisję SSB, USB albo LSB
- **THEN** filtr Band Mapy pokazuje PHONE, a na skali są spoty w SSB

#### Scenario: Emisja cyfrowa
- **GIVEN** aktywne zawody PGA-DIGI i spot SP1ABC na 3 585,0 kHz z emisją DIGI
- **WHEN** operator wybiera w New QSO emisję RTTY
- **THEN** filtr Band Mapy pokazuje DIGI, a SP1ABC jest na skali

#### Scenario: Zmiana emisji w radiu
- **GIVEN** aktywne zawody SP DX i filtr Band Mapy ustawiony na CW
- **WHEN** operator przełącza połączone radio na USB
- **THEN** New QSO ma emisję USB, a filtr Band Mapy nadal pokazuje CW

#### Scenario: Kliknięcie spotu
- **GIVEN** aktywne zawody SP DX i filtr „Wszystkie emisje”
- **WHEN** operator klika na Band Mapie spot w SSB
- **THEN** New QSO ma emisję SSB, a filtr nadal pokazuje „Wszystkie emisje”
