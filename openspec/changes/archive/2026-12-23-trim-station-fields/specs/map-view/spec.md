# Spec Delta

## MODIFIED Requirements

### Requirement: Pozycja własnej stacji
Okno Mapa SHALL zaznaczać pozycję własnej stacji w środku lokatora stacji z aktywnego Profilu QSO. Gdy nie ma aktywnego profilu albo profil nie ma lokatora, mapa MUST NOT pokazywać znacznika własnej stacji ani azymutu i odległości.

#### Scenario: Pozycja z lokatora profilu
- **GIVEN** aktywny Profil QSO z lokatorem KN09
- **WHEN** użytkownik otwiera okno Mapa
- **THEN** mapa zaznacza własną stację w środku pola KN09

#### Scenario: Zmiana aktywnego profilu
- **GIVEN** okno Mapa z pozycją z profilu domowego
- **WHEN** użytkownik wybiera profil SOTA z innym lokatorem
- **THEN** znacznik własnej stacji przenosi się na pozycję z profilu SOTA

#### Scenario: Profil bez pozycji
- **GIVEN** aktywny Profil QSO bez lokatora, w New QSO wpisany lokator JO62
- **WHEN** użytkownik otwiera okno Mapa
- **THEN** mapa zaznacza tylko korespondenta, bez znacznika własnej stacji i bez azymutu i odległości
