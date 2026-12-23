# Spec Delta

## MODIFIED Requirements

### Requirement: Okna programu
Program SHALL udostępniać okna robocze (New QSO, Log, Last QSO oraz okna dodawane przez kolejne funkcje, na przykład Mapa i Cluster) i okno Ustawień. Każde okno robocze poza oknem głównym oraz okno Ustawień MUST dać się otworzyć i zamknąć z menu programu. Okno Łączności dyplomu MUST NOT mieć pozycji w menu, bo otwiera się z okna Dyplomy.

#### Scenario: Otwarcie zamkniętego okna z menu
- **GIVEN** okno Log jest zamknięte
- **WHEN** użytkownik wybiera Log z menu okien
- **THEN** program pokazuje okno Log

#### Scenario: Łączności dyplomu poza menu
- **GIVEN** otwarte okno Łączności dyplomu
- **WHEN** użytkownik otwiera menu Okno i menu Dyplomy
- **THEN** żadne z nich nie ma pozycji tego okna

### Requirement: Pierwszy układ trybu Contest
Gdy dla trybu Contest w bieżącym trybie okien nie ma zapisanego układu, program SHALL przyjąć kopię bieżącego układu Standard. Okna Ustawień, Edycji QSO, Dziennika, Dyplomów i Łączności dyplomu MUST zachować stan otwarcia przy zmianie trybu pracy.

#### Scenario: Pierwsze wejście w tryb Contest
- **GIVEN** brak zapisanego układu Contest
- **WHEN** operator pierwszy raz przechodzi w tryb Contest
- **THEN** okna pozostają takie jak w trybie Standard, a późniejsze zmiany zapisują się już tylko w układzie Contest

#### Scenario: Okna niezależne od trybu pracy
- **GIVEN** otwarte okno Dziennik
- **WHEN** operator przechodzi w tryb Contest albo z niego wychodzi
- **THEN** okno Dziennik pozostaje otwarte

#### Scenario: Dyplomy niezależne od trybu pracy
- **GIVEN** otwarte okno Dyplomy
- **WHEN** operator przechodzi w tryb Contest albo z niego wychodzi
- **THEN** okno Dyplomy pozostaje otwarte

#### Scenario: Łączności dyplomu niezależne od trybu pracy
- **GIVEN** otwarte okno Łączności dyplomu z podmiotem 1A
- **WHEN** operator przechodzi w tryb Contest albo z niego wychodzi
- **THEN** okno pozostaje otwarte z tymi samymi filtrami
