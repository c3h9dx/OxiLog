## ADDED Requirements

### Requirement: Emisja ogólna w dozwolonych emisjach zawodów
Emisja QSO SHALL spełniać listę dozwolonych emisji zawodów, gdy lista zawiera tę emisję albo jej emisję ogólną ADIF (`MODE`). USB i LSB MUST liczyć się jako SSB, a podtryby, np. FT4, jako ich emisja ogólna. Ta sama zasada MUST obowiązywać przy zapisie QSO w trybie Contest, w wyniku zawodów, przy wejściu w tryb Contest i w eksporcie Cabrillo.

#### Scenario: USB w zawodach SSB
- **GIVEN** tryb Contest z CQ WW DX SSB i radio na USB
- **WHEN** operator zapisuje QSO z DL1ABC na 14,2 MHz
- **THEN** QSO zapisuje się z emisją USB i liczy do wyniku zawodów

#### Scenario: Wejście w zawody z wstęgą
- **GIVEN** tryb Standard z emisją LSB w New QSO
- **WHEN** operator wchodzi w zawody CQ WW DX SSB
- **THEN** New QSO zachowuje emisję LSB

#### Scenario: Emisja spoza zawodów
- **GIVEN** tryb Contest z CQ WW DX SSB
- **WHEN** operator zapisuje QSO z emisją FT8
- **THEN** program odmawia zapisu, bo FT8 nie jest dozwolone w tych zawodach
