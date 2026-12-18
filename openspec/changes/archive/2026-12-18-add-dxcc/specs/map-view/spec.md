# Spec Delta

## MODIFIED Requirements

### Requirement: Pozycja korespondenta
Gdy w oknie New QSO wpisano poprawny lokator korespondenta, okno Mapa SHALL zaznaczać korespondenta w środku tego lokatora. Bez poprawnego lokatora, gdy znak ma kraj DXCC, mapa MUST zaznaczać korespondenta w środku tego kraju, a azymut (na mapie i w New QSO) MUST mieć znak „≈”. Gdy nie ma ani lokatora, ani kraju, mapa MUST NOT pokazywać znacznika korespondenta. Mapa MUST nadążać za zmianami pól na bieżąco, bez zapisu QSO.

#### Scenario: Wpisanie lokatora
- **GIVEN** otwarte okna New QSO i Mapa
- **WHEN** użytkownik wpisuje lokator JO62 w New QSO
- **THEN** mapa zaznacza korespondenta w środku pola JO62

#### Scenario: Wyczyszczenie pól po zapisie
- **GIVEN** mapa ze znacznikiem korespondenta
- **WHEN** użytkownik zapisuje QSO i pola łączności zostają wyczyszczone
- **THEN** znacznik korespondenta znika z mapy

#### Scenario: Pozycja z kraju DXCC
- **GIVEN** otwarte okna New QSO i Mapa, dostępna lista krajów
- **WHEN** użytkownik wpisuje znak JA1ABC bez lokatora
- **THEN** mapa zaznacza korespondenta w środku Japonii, a napis z azymutem i odległością na mapie oraz azymut w New QSO zaczynają się od „≈”
