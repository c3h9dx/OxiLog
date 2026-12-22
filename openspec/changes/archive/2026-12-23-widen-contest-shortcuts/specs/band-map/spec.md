# Spec Delta

## MODIFIED Requirements

### Requirement: Kiedy skok nie działa
Skrót skoku SHALL działać z każdego okna i każdej ramki programu, poza oknami Ustawienia i Edycja QSO. MUST NOT zmieniać New QSO ani przestrajać radia w trybie Standard, przy otwartym oknie dialogowym i przy zamkniętym oknie Band Map. W oknie Operator te same klawisze MUST nadal przesuwać wyróżnienie na liście operatorów.

#### Scenario: Skok z okna Log
- **GIVEN** aktywne zawody w trybie wielookienkowym, otwarta Band Mapa ze stacją DL1ABC powyżej bieżącej częstotliwości i aktywne okno Log
- **WHEN** operator naciska Ctrl+↑
- **THEN** New QSO ma znak DL1ABC, okno z New QSO staje się aktywne, a kursor jest w polu znaku

#### Scenario: Tryb Standard
- **GIVEN** tryb Standard, znak DL1ABC w New QSO i stacje na Band Mapie
- **WHEN** operator naciska Ctrl+↑
- **THEN** New QSO i częstotliwość radia się nie zmieniają

#### Scenario: Otwarte okno Operator
- **GIVEN** aktywne zawody, stacje na Band Mapie i otwarte okno Operator
- **WHEN** operator naciska Ctrl+↓
- **THEN** przesuwa się wyróżnienie na liście operatorów, a New QSO się nie zmienia
