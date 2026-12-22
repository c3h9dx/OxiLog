# Spec Delta

## ADDED Requirements

### Requirement: Lista emisji Band Mapy
Okno Band Map SHALL mieć nad skalą listę wyboru emisji z pozycjami: wszystkie emisje, grupy Fonia i Cyfrowe oraz emisje zaznaczone na karcie Emisje w Ustawieniach. Pozycja wszystkich emisji i obie grupy MUST być na liście zawsze. Domyślnie MUST być wybrane wszystkie emisje. Gdy operator odznaczy w Ustawieniach emisję wybraną na Band Mapie, wybór MUST wrócić do wszystkich emisji.

#### Scenario: Pierwsze otwarcie
- **GIVEN** ustawienia bez zapisanego wyboru emisji i znana częstotliwość na 20M
- **WHEN** operator otwiera okno Band Map
- **THEN** nad skalą jest lista z wybraną pozycją „Wszystkie emisje”, a skala pokazuje spoty we wszystkich emisjach

#### Scenario: Odznaczenie wybranej emisji
- **GIVEN** wybrana na Band Mapie emisja FT4
- **WHEN** operator odznacza FT4 na karcie Emisje, a potem zaznacza ją ponownie
- **THEN** po odznaczeniu FT4 znika z listy, a Band Mapa pokazuje wszystkie emisje, także po ponownym zaznaczeniu

### Requirement: Filtr emisji Band Mapy
Skala MUST pokazywać tylko spoty, których emisja należy do wybranej grupy albo jest wybraną emisją. Grupy MUST obejmować także emisje odznaczone w Ustawieniach. Spot w ogólnym SSB MUST pasować także do USB i LSB, a spot w USB albo LSB do SSB. Spot bez emisji MUST pasować do każdego wyboru. Spoty niepasujące MUST NOT być liczone jako pominięte podpisy.

#### Scenario: Pojedyncza emisja
- **GIVEN** okno Band Map na 20M ze spotami DL1ABC w FT8, OK1XYZ w FT4 i G4ABC w CW w widocznym zakresie skali
- **WHEN** operator wybiera z listy FT8
- **THEN** na skali zostaje tylko DL1ABC, bez licznika pominiętych podpisów

#### Scenario: Grupa emisji
- **GIVEN** okno Band Map na 20M ze spotami w FT8, RTTY, JT9 i CW w widocznym zakresie skali, emisja JT9 odznaczona w Ustawieniach
- **WHEN** operator wybiera z listy Cyfrowe
- **THEN** skala pokazuje spoty w FT8, RTTY i JT9, a spotu w CW nie pokazuje

#### Scenario: Wstęga boczna
- **GIVEN** emisja USB zaznaczona na karcie Emisje i spot OK1XYZ w SSB w widocznym zakresie skali
- **WHEN** operator wybiera z listy USB
- **THEN** skala pokazuje OK1XYZ

#### Scenario: Spot bez emisji
- **GIVEN** spot JA1ABC na 14 074,0 kHz, dla którego program nie ustalił emisji
- **WHEN** operator wybiera kolejno CW, Fonia i FT8
- **THEN** skala za każdym razem pokazuje JA1ABC

#### Scenario: Nowy spot przy włączonym filtrze
- **GIVEN** okno Band Map na 20M z wybraną emisją CW
- **WHEN** cluster przysyła spot DL1ABC w CW i spot OK1XYZ w SSB, oba w widocznym zakresie skali
- **THEN** na skali pojawia się tylko DL1ABC

#### Scenario: Powrót do wszystkich emisji
- **GIVEN** wybrana emisja CW i spot OK1XYZ w SSB, którego skala nie pokazuje
- **WHEN** operator wybiera wszystkie emisje
- **THEN** OK1XYZ pojawia się na skali

### Requirement: Zasięg i trwałość filtra emisji
Filtr emisji SHALL dotyczyć tylko tego, co pokazuje skala Band Mapy: okno Cluster i pozostałe okna MUST działać bez zmian, a zmiana filtra MUST NOT przestrajać radia ani zmieniać New QSO. Polecenia czyszczenia Band Mapy MUST obejmować także spoty ukryte przez filtr. Wybór MUST obowiązywać na wszystkich pasmach i być zapamiętany lokalnie.

#### Scenario: Okno Cluster przy włączonym filtrze
- **GIVEN** spot OK1XYZ w SSB widoczny w oknie Cluster i na Band Mapie, radio na 14 025 kHz
- **WHEN** operator wybiera na Band Mapie CW
- **THEN** OK1XYZ znika ze skali, a w oknie Cluster zostaje, radio i New QSO się nie zmieniają

#### Scenario: Ponowne uruchomienie
- **GIVEN** wybrana grupa Cyfrowe
- **WHEN** operator zmienia pasmo, a potem uruchamia program ponownie
- **THEN** na liście nadal jest wybrana grupa Cyfrowe

#### Scenario: Czyszczenie przy włączonym filtrze
- **GIVEN** spoty w CW i SSB na 20M oraz wybrana emisja CW
- **WHEN** operator wybiera „Wyczyść wszystkie pasma”, a potem wszystkie emisje
- **THEN** skala nie pokazuje żadnego z tych spotów

## MODIFIED Requirements

### Requirement: Spoty na skali
Spoty z bieżącego pasma pasujące do filtra emisji, poza wyczyszczonymi z Band Mapy, SHALL być rysowane po prawej stronie skali, przy swoich częstotliwościach, ze znakiem stacji. Podpisy spotów MUST NOT nakładać się na siebie: bliskie spoty są rozsuwane, a każdy podpis jest połączony z punktem swojej częstotliwości. Spoty starsze niż 15 minut MUST być rysowane bledziej. Lewa strona skali MUST pozostać wolna na stanowiska teamu.

#### Scenario: Spoty obok siebie
- **GIVEN** spoty DL1ABC na 14 025,0 kHz i OK1XYZ na 14 025,2 kHz
- **WHEN** użytkownik patrzy na okno Band Map
- **THEN** oba znaki są czytelne, jeden pod drugim, każdy połączony ze swoją częstotliwością na skali

#### Scenario: Nowy spot
- **GIVEN** otwarte okno Band Map na paśmie 20M, wybrane wszystkie emisje
- **WHEN** cluster przysyła spot na 14 030 kHz
- **THEN** spot pojawia się na skali bez działania użytkownika
