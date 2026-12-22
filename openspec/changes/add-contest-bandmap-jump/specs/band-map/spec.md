# Spec Delta

## ADDED Requirements

### Requirement: Skok po stacjach Band Mapy
W trybie Contest z otwartym oknem Band Map pokazującym skalę Ctrl+↑ i Ctrl+↓ (Cmd+↑ i Cmd+↓ na macOS) SHALL wybierać najbliższą stację z Band Mapy o odpowiednio wyższej albo niższej częstotliwości niż bieżąca. Skok MUST wypełniać New QSO i przestrajać połączone radio tak samo jak kliknięcie stacji na skali, a kursor MUST być w polu znaku. Gdy w danym kierunku nie ma stacji, skrót MUST NOT niczego zmieniać.

#### Scenario: Skok w górę
- **GIVEN** aktywne zawody, połączone radio na 14 025,0 kHz i stacje DL1ABC na 14 027,0 kHz oraz OK1XYZ na 14 031,0 kHz w CW na Band Mapie
- **WHEN** operator naciska Ctrl+↑
- **THEN** New QSO ma znak DL1ABC, częstotliwość 14 027,0 kHz i emisję CW, a radio stoi na 14 027,0 kHz w CW

#### Scenario: Szybkie kolejne skoki
- **GIVEN** sytuacja ze scenariusza „Skok w górę”
- **WHEN** operator naciska Ctrl+↑ dwa razy, zanim program odczyta z radia nową częstotliwość
- **THEN** New QSO ma znak OK1XYZ, a radio stoi na 14 031,0 kHz

#### Scenario: Powrót w dół
- **GIVEN** skok do OK1XYZ na 14 031,0 kHz i stacja DL1ABC na 14 027,0 kHz
- **WHEN** operator naciska Ctrl+↓
- **THEN** New QSO ma znak DL1ABC, a radio stoi na 14 027,0 kHz

#### Scenario: Dwie stacje na jednej częstotliwości
- **GIVEN** stacje DL1ABC i OK1XYZ na 14 027,0 kHz oraz G4ABC na 14 031,0 kHz
- **WHEN** operator, zaczynając od 14 025,0 kHz, naciska Ctrl+↑ trzy razy
- **THEN** kolejne skoki wpisują do New QSO DL1ABC, OK1XYZ i G4ABC

#### Scenario: Koniec listy
- **GIVEN** wpisany znak OK1XYZ i brak stacji powyżej bieżącej częstotliwości na tym paśmie
- **WHEN** operator naciska Ctrl+↑
- **THEN** New QSO i częstotliwość radia się nie zmieniają

#### Scenario: Skok bez radia
- **GIVEN** sterowanie radiem wyłączone i częstotliwość 14 025,0 kHz w New QSO
- **WHEN** operator naciska Ctrl+↑
- **THEN** New QSO ma dane następnej stacji, a program nie zgłasza błędu

### Requirement: Stacje objęte skokiem
Skok SHALL obejmować stacje z całego bieżącego pasma, także spoza widocznego zakresu skali. MUST pomijać spoty niepasujące do filtra emisji Band Mapy, wyczyszczone z Band Mapy oraz duplikaty według reguły aktywnych zawodów dla pasma i emisji spotu. Pominięte duplikaty MUST pozostać na skali.

#### Scenario: Duplikat po drodze
- **GIVEN** zawody z regułą jednego QSO na paśmie, QSO z DL1ABC na 20M oraz stacje DL1ABC na 14 027,0 kHz i OK1XYZ na 14 031,0 kHz
- **WHEN** operator na 14 025,0 kHz naciska Ctrl+↑
- **THEN** New QSO ma znak OK1XYZ, a DL1ABC jest nadal na skali

#### Scenario: Filtr emisji
- **GIVEN** filtr Band Mapy ustawiony na CW, stacja DL1ABC w RTTY na 14 027,0 kHz i OK1XYZ w CW na 14 031,0 kHz
- **WHEN** operator na 14 025,0 kHz naciska Ctrl+↑
- **THEN** New QSO ma znak OK1XYZ

#### Scenario: Stacja poza widocznym zakresem
- **GIVEN** skala pokazująca 14 015–14 035 kHz i jedyna wyższa stacja OK1XYZ na 14 060,0 kHz
- **WHEN** operator na 14 025,0 kHz naciska Ctrl+↑
- **THEN** New QSO ma znak OK1XYZ, a skala przesuwa się do 14 060,0 kHz

### Requirement: Skok a tryb Run
Skok do stacji SHALL przełączać New QSO na tryb S&P. Skok z trybu Run MUST zapamiętać częstotliwość i emisję Run. Gdy program nadaje komunikat CW, skok MUST przerwać go przed przestrojeniem radia. Skrót, który nie znalazł stacji, MUST NOT zmieniać trybu ani przerywać nadawania.

#### Scenario: Skok w trybie Run
- **GIVEN** tryb Run i trwające nadawanie CQ na 14 025,0 kHz oraz stacja DL1ABC na 14 027,0 kHz
- **WHEN** operator naciska Ctrl+↑
- **THEN** nadawanie się kończy, radio przestraja się na 14 027,0 kHz, a New QSO ma znak DL1ABC i tryb S&P

#### Scenario: Brak stacji w trybie Run
- **GIVEN** tryb Run, trwające nadawanie CQ i brak innych stacji na paśmie
- **WHEN** operator naciska Ctrl+↑
- **THEN** nadawanie trwa, a New QSO zostaje w trybie Run

### Requirement: Kiedy skok nie działa
Skrót skoku MUST NOT zmieniać New QSO ani przestrajać radia w trybie Standard, przy otwartym oknie dialogowym i przy zamkniętym oknie Band Map. W oknie Operator te same klawisze MUST nadal przesuwać wyróżnienie na liście operatorów.

#### Scenario: Tryb Standard
- **GIVEN** tryb Standard, znak DL1ABC w New QSO i stacje na Band Mapie
- **WHEN** operator naciska Ctrl+↑
- **THEN** New QSO i częstotliwość radia się nie zmieniają

#### Scenario: Otwarte okno Operator
- **GIVEN** aktywne zawody, stacje na Band Mapie i otwarte okno Operator
- **WHEN** operator naciska Ctrl+↓
- **THEN** przesuwa się wyróżnienie na liście operatorów, a New QSO się nie zmienia
