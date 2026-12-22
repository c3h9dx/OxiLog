# Spec Delta

## ADDED Requirements

### Requirement: Menu podręczne Band Mapy
Naciśnięcie prawego przycisku myszy na skali SHALL otwierać przy kursorze menu z poleceniami „Wyczyść starsze niż 15 min” (z nazwą bieżącego pasma) i „Wyczyść wszystkie pasma”. Menu MUST mieścić się w oknie Band Map. Prawy przycisk MUST NOT przestrajać radia ani zmieniać New QSO. Polecenie, które nie usunęłoby ze skali żadnego spotu (także spoza widocznego zakresu), MUST być nieaktywne.

#### Scenario: Otwarcie menu
- **GIVEN** połączone radio na 14 025 kHz i okno Band Map ze spotami z pasma 20M, w tym starszymi niż 15 minut
- **WHEN** operator naciska prawy przycisk na skali, także na podpisie spotu
- **THEN** przy kursorze pojawia się menu z aktywnymi poleceniami „Wyczyść starsze niż 15 min (20M)” i „Wyczyść wszystkie pasma”, a radio i New QSO się nie zmieniają

#### Scenario: Menu przy krawędzi okna
- **WHEN** operator naciska prawy przycisk w prawym dolnym rogu skali
- **THEN** całe menu jest widoczne w oknie Band Map

#### Scenario: Brak spotów do wyczyszczenia
- **GIVEN** okno Band Map na 20M, na którym wszystkie spoty mają mniej niż 15 minut
- **WHEN** operator otwiera menu
- **THEN** „Wyczyść starsze niż 15 min (20M)” jest nieaktywne, a „Wyczyść wszystkie pasma” aktywne

### Requirement: Zamykanie menu Band Mapy
Menu SHALL zamykać się po wybraniu polecenia, po kliknięciu poza nim w oknie Band Map i po naciśnięciu Esc w oknie, w którym jest Band Mapa. Zamknięcie bez wyboru polecenia MUST NOT przestrajać radia, zmieniać New QSO ani usuwać spotów.

#### Scenario: Kliknięcie poza menu
- **GIVEN** otwarte menu i połączone radio na 14 025 kHz
- **WHEN** operator klika skalę poza menu
- **THEN** menu się zamyka, a radio zostaje na 14 025 kHz

#### Scenario: Esc przy wpisanym znaku
- **GIVEN** tryb jednookienkowy, znak DL1ABC w New QSO i otwarte menu Band Mapy
- **WHEN** operator naciska Esc
- **THEN** menu się zamyka, a znak DL1ABC zostaje w New QSO

### Requirement: Czyszczenie starszych spotów
Polecenie „Wyczyść starsze niż 15 min” SHALL usuwać z Band Mapy spoty pasma podanego w menu, które w chwili wyboru są starsze niż 15 minut, także poza widocznym zakresem skali. Nowsze spoty i spoty z innych pasm MUST pozostać. Spoty, które przekroczą 15 minut później, MUST pozostać na skali do następnego czyszczenia albo wygaśnięcia.

#### Scenario: Stare i nowe spoty
- **GIVEN** okno Band Map na 20M ze spotem DL1ABC sprzed 20 minut i OK1XYZ sprzed 5 minut oraz spot G4ABC na 40M sprzed 20 minut
- **WHEN** operator wybiera „Wyczyść starsze niż 15 min (20M)”
- **THEN** na skali 20M zostaje tylko OK1XYZ, a po przejściu na 40M skala nadal pokazuje G4ABC

#### Scenario: Spot starzeje się po czyszczeniu
- **GIVEN** spot OK1XYZ, który w chwili czyszczenia miał 5 minut
- **WHEN** mija kolejne 15 minut
- **THEN** OK1XYZ jest nadal na skali, rysowany bledziej

### Requirement: Czyszczenie wszystkich pasm
Polecenie „Wyczyść wszystkie pasma” SHALL usuwać z Band Mapy wszystkie spoty ze wszystkich pasm, które program ma w chwili wyboru, niezależnie od ich wieku i widocznego zakresu skali.

#### Scenario: Czyszczenie na dwóch pasmach
- **GIVEN** spoty na 20M i 40M oraz okno Band Map na 20M
- **WHEN** operator wybiera „Wyczyść wszystkie pasma”
- **THEN** skala 20M nie ma spotów ani liczników pominiętych podpisów, a po przejściu na 40M skala też jest bez spotów

### Requirement: Zasięg i trwałość czyszczenia
Czyszczenie SHALL dotyczyć tylko Band Mapy: okno Cluster i pozostałe okna MUST nadal korzystać ze wszystkich spotów. Wyczyszczona stacja MUST wrócić na skalę po otrzymaniu jej spotu nowszego niż wyczyszczony. Ten sam spot przysłany ponownie ani starszy spot tej stacji w tej samej emisji i paśmie MUST NOT przywracać jej na skalę.

#### Scenario: Okno Cluster po czyszczeniu
- **GIVEN** spot DL1ABC widoczny w oknie Cluster i na Band Mapie
- **WHEN** operator wybiera „Wyczyść wszystkie pasma”
- **THEN** DL1ABC znika ze skali, a w oknie Cluster zostaje

#### Scenario: Nowy spot wyczyszczonej stacji
- **GIVEN** wyczyszczony spot DL1ABC z 12:34 UTC na 14 025,0 kHz w CW
- **WHEN** cluster przysyła spot DL1ABC z 12:50 UTC na 14 025,0 kHz w CW
- **THEN** DL1ABC wraca na skalę

#### Scenario: Ten sam spot z drugiego serwera
- **GIVEN** wyczyszczony spot DL1ABC odebrany z serwera SOTA
- **WHEN** serwer GB7DJK przysyła ten sam spot
- **THEN** DL1ABC nie wraca na skalę

#### Scenario: Starszy spot po czyszczeniu
- **GIVEN** wyczyszczony spot DL1ABC z 12:34 UTC na 14 031,0 kHz w CW
- **WHEN** odpowiedź na `sh/dx` przynosi spot DL1ABC z 12:20 UTC na 14 025,0 kHz w CW
- **THEN** skala nie pokazuje DL1ABC, a okno Cluster ma oba spoty

## MODIFIED Requirements

### Requirement: Spoty na skali
Spoty z bieżącego pasma, poza wyczyszczonymi z Band Mapy, SHALL być rysowane po prawej stronie skali, przy swoich częstotliwościach, ze znakiem stacji. Podpisy spotów MUST NOT nakładać się na siebie: bliskie spoty są rozsuwane, a każdy podpis jest połączony z punktem swojej częstotliwości. Spoty starsze niż 15 minut MUST być rysowane bledziej. Lewa strona skali MUST pozostać wolna na stanowiska teamu.

#### Scenario: Spoty obok siebie
- **GIVEN** spoty DL1ABC na 14 025,0 kHz i OK1XYZ na 14 025,2 kHz
- **WHEN** użytkownik patrzy na okno Band Map
- **THEN** oba znaki są czytelne, jeden pod drugim, każdy połączony ze swoją częstotliwością na skali

#### Scenario: Nowy spot
- **GIVEN** otwarte okno Band Map na paśmie 20M
- **WHEN** cluster przysyła spot na 14 030 kHz
- **THEN** spot pojawia się na skali bez działania użytkownika
