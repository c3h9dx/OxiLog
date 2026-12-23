# Spec Delta

## MODIFIED Requirements

### Requirement: Lista emisji Band Mapy
Okno Band Map SHALL mieć nad skalą listę wyboru z dokładnie czterema pozycjami w tej kolejności: „Wszystkie emisje”, „CW”, „DIGI” i „PHONE”. Lista MUST być taka sama w trybie Standard i Contest oraz MUST NOT zależeć od karty Emisje w Ustawieniach ani od zawodów. Domyślnie MUST być wybrane „Wszystkie emisje”. Zapisany wybór spoza listy MUST oznaczać wszystkie emisje, bez utraty pozostałych ustawień.

#### Scenario: Pierwsze otwarcie
- **GIVEN** ustawienia bez zapisanego wyboru emisji i znana częstotliwość na 20M
- **WHEN** operator otwiera okno Band Map
- **THEN** nad skalą jest lista z wybraną pozycją „Wszystkie emisje”, a skala pokazuje spoty we wszystkich emisjach

#### Scenario: Lista w zawodach
- **GIVEN** aktywne zawody PGA-DIGI z emisjami RTTY i PSK
- **WHEN** operator rozwija listę nad skalą
- **THEN** lista ma pozycje „Wszystkie emisje”, „CW”, „DIGI” i „PHONE”

#### Scenario: Odznaczenie wybranej emisji
- **GIVEN** wybrana na Band Mapie pozycja CW
- **WHEN** operator odznacza CW na karcie Emisje
- **THEN** lista Band Mapy się nie zmienia i nadal jest na niej wybrane CW

#### Scenario: Zapisana pojedyncza emisja
- **GIVEN** plik ustawień z filtrem RTTY i nazwą stanowiska RUN1
- **WHEN** operator uruchamia program i otwiera Band Map
- **THEN** wybrane są „Wszystkie emisje”, a nazwa stanowiska to nadal RUN1

### Requirement: Filtr emisji Band Mapy
Skala MUST pokazywać tylko spoty, których emisja należy do wybranej grupy: CW, DIGI (wszystkie emisje cyfrowe, także nieznana emisja DIGI) albo PHONE (SSB, USB, LSB, AM, FM i fonia cyfrowa). Spot bez emisji MUST pasować do każdego wyboru. Spoty niepasujące MUST NOT być liczone jako pominięte podpisy.

#### Scenario: Pojedyncza emisja
- **GIVEN** okno Band Map na 20M ze spotami DL1ABC w FT8 i G4ABC w CW w widocznym zakresie skali
- **WHEN** operator wybiera z listy CW
- **THEN** na skali zostaje tylko G4ABC, bez licznika pominiętych podpisów

#### Scenario: Grupa emisji
- **GIVEN** okno Band Map na 20M ze spotami w FT8, RTTY, JT9, DIGI, CW i SSB w widocznym zakresie skali
- **WHEN** operator wybiera z listy DIGI
- **THEN** skala pokazuje spoty w FT8, RTTY, JT9 i DIGI, a w CW i SSB nie, bez licznika pominiętych podpisów

#### Scenario: Grupa PHONE
- **GIVEN** spoty w SSB, USB, FM, CW i DIGI w widocznym zakresie skali
- **WHEN** operator wybiera z listy PHONE
- **THEN** skala pokazuje spoty w SSB, USB i FM, a w CW i DIGI nie

#### Scenario: Wstęga boczna
- **GIVEN** spoty DL1ABC w USB i OK1XYZ w SSB w widocznym zakresie skali
- **WHEN** operator wybiera z listy PHONE
- **THEN** skala pokazuje oba spoty

#### Scenario: Nieznana emisja cyfrowa
- **GIVEN** spot DL1ABC na 14 085,0 kHz z emisją DIGI w widocznym zakresie skali
- **WHEN** operator wybiera kolejno DIGI, CW i PHONE
- **THEN** skala pokazuje DL1ABC tylko przy DIGI

#### Scenario: Spot bez nazwy emisji w komentarzu
- **GIVEN** domyślne granice pasm i spot DL1ABC na 7 150,0 kHz bez nazwy emisji w komentarzu
- **WHEN** operator wybiera kolejno PHONE, CW i DIGI
- **THEN** skala pokazuje DL1ABC tylko przy PHONE

#### Scenario: Spot bez emisji
- **GIVEN** okno Band Map na 70CM i spot JA1ABC na 432 200,0 kHz, dla którego program nie ustalił emisji
- **WHEN** operator wybiera kolejno CW, DIGI i PHONE
- **THEN** skala za każdym razem pokazuje JA1ABC

#### Scenario: Nowy spot przy włączonym filtrze
- **GIVEN** okno Band Map na 20M z wybraną pozycją CW
- **WHEN** cluster przysyła spot DL1ABC w CW i spot OK1XYZ w SSB, oba w widocznym zakresie skali
- **THEN** na skali pojawia się tylko DL1ABC

#### Scenario: Powrót do wszystkich emisji
- **GIVEN** wybrana pozycja CW i spot OK1XYZ w SSB, którego skala nie pokazuje
- **WHEN** operator wybiera „Wszystkie emisje”
- **THEN** OK1XYZ pojawia się na skali

### Requirement: Zasięg i trwałość filtra emisji
Filtr emisji SHALL dotyczyć tego, co pokazuje skala Band Mapy, i stacji objętych skokiem: okno Cluster i pozostałe okna MUST działać bez zmian, a zmiana filtra MUST NOT przestrajać radia ani zmieniać New QSO. Polecenia czyszczenia Band Mapy MUST obejmować także spoty ukryte przez filtr. Wybór MUST obowiązywać na wszystkich pasmach, zostawać po wejściu w zawody i wyjściu z nich oraz być zapamiętany lokalnie.

#### Scenario: Okno Cluster przy włączonym filtrze
- **GIVEN** spot OK1XYZ w SSB widoczny w oknie Cluster i na Band Mapie, radio na 14 025 kHz
- **WHEN** operator wybiera na Band Mapie CW
- **THEN** OK1XYZ znika ze skali, a w oknie Cluster zostaje, radio i New QSO się nie zmieniają

#### Scenario: Ponowne uruchomienie
- **GIVEN** wybrana pozycja DIGI
- **WHEN** operator zmienia pasmo, a potem uruchamia program ponownie
- **THEN** na liście nadal jest wybrana pozycja DIGI

#### Scenario: Wyjście z zawodów
- **GIVEN** aktywne zawody i filtr DIGI
- **WHEN** operator przełącza program na tryb Standard
- **THEN** filtr nadal pokazuje DIGI

#### Scenario: Czyszczenie przy włączonym filtrze
- **GIVEN** spoty w CW i SSB na 20M oraz wybrana pozycja CW
- **WHEN** operator wybiera „Wyczyść wszystkie pasma”, a potem „Wszystkie emisje”
- **THEN** skala nie pokazuje żadnego z tych spotów

## REMOVED Requirements

### Requirement: Emisje zawodów na liście Band Mapy
**Reason**: Lista ma stałe grupy, więc emisje zawodów nie mają na niej osobnych pozycji.
**Migration**: Zamiast emisji zawodów operator wybiera grupę, np. DIGI zamiast PSK. Wybór emisji w New QSO ustawia grupę sam.
