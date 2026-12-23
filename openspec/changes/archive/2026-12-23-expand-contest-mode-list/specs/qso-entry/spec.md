# Spec Delta

## MODIFIED Requirements

### Requirement: Lista emisji w układzie Contest
W układzie Contest emisję SHALL wybierać się z listy zawierającej emisje z definicji zawodów w kolejności z definicji, a po każdej z nich znane programowi emisje, które się do niej zaliczają. Żadna emisja MUST NOT powtarzać się na liście. Gdy definicja nie podaje emisji, lista MUST zawierać emisje zaznaczone na karcie Emisje w Ustawieniach. Pole MUST pokazywać bieżącą emisję także wtedy, gdy nie ma jej na liście, np. ustawioną przez radio.

#### Scenario: Emisje zawodów
- **GIVEN** aktywne zawody SP DX z emisjami CW i SSB, na karcie Emisje zaznaczone także FT8 i RTTY, a USB i LSB niezaznaczone
- **WHEN** operator rozwija listę emisji w New QSO
- **THEN** lista ma kolejno pozycje CW, SSB, USB i LSB

#### Scenario: Podtryby PSK
- **GIVEN** aktywne zawody PGA-DIGI z emisjami RTTY i PSK
- **WHEN** operator rozwija listę emisji w New QSO
- **THEN** lista ma kolejno pozycje RTTY, PSK, PSK31, PSK63 i PSK125

#### Scenario: Zawody tylko na CW
- **GIVEN** aktywne zawody CQ WW DX CW
- **WHEN** operator rozwija listę emisji w New QSO
- **THEN** lista ma tylko pozycję CW

#### Scenario: Wybór wstęgi
- **GIVEN** aktywne zawody SP DX, połączone radio na 7 150 kHz w LSB
- **WHEN** operator wybiera w New QSO emisję USB
- **THEN** radio przechodzi na USB i zostaje na 7 150 kHz, a zapisane QSO ma emisję USB i liczy się do wyniku

#### Scenario: Zawody bez podanych emisji
- **GIVEN** aktywne zawody, których definicja nie podaje emisji, a na karcie Emisje zaznaczone tylko CW, SSB i FT8
- **WHEN** operator rozwija listę emisji w New QSO
- **THEN** lista ma pozycje CW, SSB i FT8

#### Scenario: Wstęga z radia
- **GIVEN** aktywne zawody SP DX i emisja CW w New QSO
- **WHEN** operator przełącza połączone radio na USB
- **THEN** pole emisji pokazuje USB, a USB jest wybraną pozycją listy
