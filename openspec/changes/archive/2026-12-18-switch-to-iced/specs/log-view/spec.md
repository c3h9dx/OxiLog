# Spec Delta

## MODIFIED Requirements

### Requirement: Edycja QSO z listy
Dwukrotne kliknięcie QSO w oknie Log albo Last QSO SHALL otwierać okno Edycja QSO, w którym można zmienić pola łączności i nadpisania danych stacji oraz cofnąć nadpisanie. Edycja MUST stosować reguły zapisu QSO i nadpisań danych stacji. W trybie jednookienkowym Edycja QSO MUST otwierać się jako okno dialogowe nad ramkami, a w trybie wielookienkowym jako osobne okno systemowe.

#### Scenario: Cofnięcie nadpisania w Edycji QSO
- **GIVEN** QSO z nadpisanym lokatorem stacji
- **WHEN** użytkownik otwiera Edycję QSO i cofa nadpisanie lokatora
- **THEN** QSO znów dziedziczy lokator z Profilu QSO, a wyróżnienie znika w oknie Log

#### Scenario: Edycja QSO w trybie jednookienkowym
- **GIVEN** tryb jednookienkowy, ramki New QSO i Log
- **WHEN** użytkownik klika dwukrotnie QSO w oknie Log
- **THEN** Edycja QSO otwiera się jako okno dialogowe nad ramkami, a układ ramek się nie zmienia
