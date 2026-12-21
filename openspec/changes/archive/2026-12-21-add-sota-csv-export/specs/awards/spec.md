## MODIFIED Requirements

### Requirement: Menu Dyplomy
Program SHALL mieć menu „Dyplomy” położone między menu Contest a Okno. Menu SHALL mieć pozycje „Dyplomy” i „Eksportuj SOTA CSV…”, obie aktywne przy otwartym logu. Pozycja Dyplomy MUST otwierać okno Dyplomy albo przenosić je na wierzch, nigdy go nie zamykać, i MUST NOT mieć znacznika otwarcia. Pozycja Eksportuj SOTA CSV… MUST otwierać eksport SOTA.

#### Scenario: Ponowny wybór z menu
- **GIVEN** okno Dyplomy jest otwarte
- **WHEN** operator ponownie wybiera Dyplomy → Dyplomy
- **THEN** okno pozostaje otwarte i przechodzi na wierzch

#### Scenario: Bez logu
- **GIVEN** żaden log nie jest otwarty
- **WHEN** operator rozwija menu Dyplomy
- **THEN** pozycje Dyplomy i Eksportuj SOTA CSV… są nieaktywne

#### Scenario: Eksport SOTA z menu
- **GIVEN** otwarty log
- **WHEN** operator wybiera Dyplomy → Eksportuj SOTA CSV…
- **THEN** otwiera się okno wyboru zakresu eksportu SOTA
