# Zmiany specyfikacji

## ADDED Requirements

### Requirement: Mapa w trakcie zmiany rozmiaru
W trakcie zmiany rozmiaru okna albo ramki Mapa SHALL od razu wypełniać nowy obszar zgodnie z proporcją 2:1, a znaczniki, trasy i noc MUST pokrywać się z podkładem. Lądy i granice MAY być wtedy przeskalowanym rysunkiem z poprzedniego rozmiaru. Najpóźniej pół sekundy po ostatniej zmianie rozmiaru mapa MUST wyglądać tak samo jak mapa otwarta od razu w tym rozmiarze. Napisy MUST NOT być skalowane.

#### Scenario: Przeciąganie krawędzi okna
- **GIVEN** Mapa ze znacznikiem własnej stacji w lokatorze JO90
- **WHEN** użytkownik przeciąga krawędź okna i mapa rośnie z 600 × 300 px do 900 × 450 px
- **THEN** w każdej chwili mapa ma proporcje 2:1, znacznik jest w tym samym miejscu na lądzie, a napisy mają stałą wielkość

#### Scenario: Koniec zmiany rozmiaru
- **GIVEN** mapa powiększona z 600 × 300 px do 900 × 450 px
- **WHEN** od ostatniej zmiany rozmiaru mija pół sekundy
- **THEN** granice państw mają taką samą grubość jak na mapie otwartej od razu w rozmiarze 900 × 450 px

#### Scenario: Zmiana motywu w trakcie zmiany rozmiaru
- **GIVEN** mapa z podkładem przeskalowanym z poprzedniego rozmiaru
- **WHEN** interfejs zmienia motyw
- **THEN** woda, ląd i granice od razu mają kolory nowego motywu
