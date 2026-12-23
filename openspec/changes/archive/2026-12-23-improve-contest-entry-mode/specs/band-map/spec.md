# Spec Delta

## ADDED Requirements

### Requirement: Emisje zawodów na liście Band Mapy
W trybie Contest lista emisji Band Mapy SHALL zawierać także emisje z definicji aktywnych zawodów niezaznaczone na karcie Emisje. Wybrana emisja ogólna MUST obejmować spoty w jej podtrybach. Po zmianie zawodów albo wyjściu z trybu Contest wybór, którego nie ma już na liście, MUST wrócić do wszystkich emisji.

#### Scenario: PSK w PGA-DIGI
- **GIVEN** aktywne zawody PGA-DIGI i spoty na 80M w PSK31, RTTY i CW
- **WHEN** operator wybiera na Band Mapie PSK
- **THEN** skala pokazuje spot w PSK31, a nie pokazuje spotów w RTTY i CW

#### Scenario: Wyjście z zawodów
- **GIVEN** aktywne zawody PGA-DIGI i filtr ustawiony na PSK
- **WHEN** operator przełącza program na tryb Standard
- **THEN** lista Band Mapy nie ma pozycji PSK i pokazuje wybrane „Wszystkie emisje”, także po powrocie do zawodów

#### Scenario: Ponowne uruchomienie w zawodach
- **GIVEN** aktywne zawody PGA-DIGI i filtr ustawiony na PSK
- **WHEN** operator zamyka i uruchamia program, a program wraca do tych zawodów
- **THEN** filtr nadal pokazuje PSK

## MODIFIED Requirements

### Requirement: Lista emisji Band Mapy
Okno Band Map SHALL mieć nad skalą listę wyboru emisji z pozycjami: wszystkie emisje, grupy Fonia i Cyfrowe, emisje zaznaczone na karcie Emisje w Ustawieniach oraz w trybie Contest emisje zawodów. Pozycja wszystkich emisji i obie grupy MUST być na liście zawsze. Domyślnie MUST być wybrane wszystkie emisje. Gdy operator odznaczy w Ustawieniach emisję wybraną na Band Mapie, wybór MUST wrócić do wszystkich emisji.

#### Scenario: Pierwsze otwarcie
- **GIVEN** ustawienia bez zapisanego wyboru emisji i znana częstotliwość na 20M
- **WHEN** operator otwiera okno Band Map
- **THEN** nad skalą jest lista z wybraną pozycją „Wszystkie emisje”, a skala pokazuje spoty we wszystkich emisjach

#### Scenario: Odznaczenie wybranej emisji
- **GIVEN** tryb Standard i wybrana na Band Mapie emisja FT4
- **WHEN** operator odznacza FT4 na karcie Emisje, a potem zaznacza ją ponownie
- **THEN** po odznaczeniu FT4 znika z listy, a Band Mapa pokazuje wszystkie emisje, także po ponownym zaznaczeniu
