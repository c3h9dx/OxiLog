# Spec Delta

## MODIFIED Requirements

### Requirement: Okna programu
Program SHALL udostępniać okna robocze (New QSO, Log, Last QSO oraz okna dodawane przez kolejne funkcje, na przykład Mapa i Cluster) i okno Ustawień. Każde okno poza oknem głównym MUST dać się otworzyć i zamknąć z menu programu.

#### Scenario: Otwarcie zamkniętego okna z menu
- **GIVEN** okno Log jest zamknięte
- **WHEN** użytkownik wybiera Log z menu okien
- **THEN** program pokazuje okno Log

### Requirement: Tryb jednookienkowy
W trybie jednookienkowym wszystkie okna robocze SHALL być ramkami wewnątrz okna głównego, ułożonymi obok siebie tak, że razem wypełniają obszar między menu a paskiem stanu. Ramki MUST NOT nakładać się na siebie. Granice między sąsiednimi ramkami MUST dać się przesuwać myszą.

#### Scenario: Podokna wewnątrz okna głównego
- **GIVEN** tryb jednookienkowy
- **WHEN** użytkownik otwiera okna New QSO i Log
- **THEN** oba okna są widoczne obok siebie wewnątrz okna głównego, żadne nie zasłania drugiego

#### Scenario: Zmiana proporcji ramek
- **GIVEN** tryb jednookienkowy, New QSO nad Logiem
- **WHEN** użytkownik przeciąga granicę między nimi w dół
- **THEN** New QSO staje się wyższe, a Log niższy o tyle samo

#### Scenario: Zamknięcie ramki
- **GIVEN** tryb jednookienkowy, otwarte New QSO, Log i Mapa
- **WHEN** użytkownik zamyka Mapę
- **THEN** Mapa znika, a sąsiednia ramka zajmuje jej miejsce

#### Scenario: Nowe okno robocze jako ramka
- **GIVEN** tryb jednookienkowy, otwarte New QSO i Log
- **WHEN** użytkownik otwiera Cluster z menu Okno
- **THEN** Cluster pojawia się jako ramka obok istniejących, bez nakładania się na nie
