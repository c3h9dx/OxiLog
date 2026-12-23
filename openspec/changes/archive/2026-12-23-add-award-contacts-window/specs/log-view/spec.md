# Spec Delta

## MODIFIED Requirements

### Requirement: Edycja QSO z listy
Dwukrotne kliknięcie QSO w oknie Log, Last QSO albo Łączności dyplomu SHALL otwierać okno Edycja QSO, w którym można zmienić pola łączności, moc i Profil QSO, a w QSO bez profilu także dane stacji. Edycja MUST stosować reguły zapisu QSO i danych stacji. W trybie jednookienkowym Edycja QSO MUST otwierać się jako okno dialogowe nad ramkami, a w trybie wielookienkowym jako osobne okno systemowe. Okno z Edycją QSO MUST być na wierzchu, także gdy QSO otwarto z innego okna systemowego.

#### Scenario: Cofnięcie nadpisania w Edycji QSO
- **GIVEN** QSO w profilu „Dom” z lokatorem stacji z importu, innym niż w profilu
- **WHEN** użytkownik wybiera w Edycji QSO profil „Wakacje” i zapisuje QSO
- **THEN** QSO dziedziczy lokator z profilu „Wakacje”, a wyróżnienie znika w oknie Log

#### Scenario: Dane stacji w Edycji QSO
- **GIVEN** jedno QSO w profilu „Dom” i jedno bez profilu
- **WHEN** użytkownik otwiera każde z nich w Edycji QSO
- **THEN** w pierwszym dane stacji są tylko do odczytu, a moc edytowalna, w drugim edytowalne są dane stacji i moc

#### Scenario: Edycja QSO w trybie jednookienkowym
- **GIVEN** tryb jednookienkowy, ramki New QSO i Log
- **WHEN** użytkownik klika dwukrotnie QSO w oknie Log
- **THEN** Edycja QSO otwiera się jako okno dialogowe nad ramkami, a układ ramek się nie zmienia

#### Scenario: Edycja QSO z okna Łączności dyplomu
- **GIVEN** tryb jednookienkowy i okno Łączności dyplomu nad oknem głównym
- **WHEN** użytkownik klika dwukrotnie QSO w oknie Łączności dyplomu
- **THEN** okno główne z Edycją tego QSO jest na wierzchu
