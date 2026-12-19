# band-map Specification

## Purpose

Określa okno Band Map: pionową skalę częstotliwości bieżącego pasma z moją częstotliwością pośrodku i spotami DX Cluster obok, z przestrajaniem radia kliknięciem.

## Requirements

### Requirement: Okno Band Map
Program SHALL udostępniać okno Band Map, które MUST dać się otworzyć i zamknąć z menu Okno i które MUST działać w trybie jednookienkowym i wielookienkowym tak jak pozostałe okna robocze.

#### Scenario: Otwarcie okna Band Map
- **GIVEN** program uruchomiony
- **WHEN** użytkownik wybiera Band Map z menu Okno
- **THEN** program pokazuje okno Band Map, a po ponownym uruchomieniu okno jest otwarte w tym samym miejscu

### Requirement: Skala częstotliwości
Okno Band Map SHALL pokazywać pionową skalę częstotliwości z opisanymi podziałkami, z wyższymi częstotliwościami u góry. Skala MUST obejmować wyłącznie bieżące pasmo: nie może wychodzić poza jego granice.

#### Scenario: Skala pasma 20M
- **GIVEN** moja częstotliwość 14 025 kHz
- **WHEN** użytkownik patrzy na okno Band Map
- **THEN** skala pokazuje częstotliwości z pasma 20M z podziałkami w kHz, wyższe u góry

### Requirement: Moja częstotliwość w środku skali
Moją częstotliwością SHALL być częstotliwość połączonego radia, a gdy radio nie jest połączone, częstotliwość z pola New QSO. Okno MUST zaznaczać ją linią i trzymać w pionowym środku skali, przesuwając skalę przy każdej zmianie; przy granicy pasma skala MUST zatrzymać się na granicy, a znacznik odsunąć od środka.

#### Scenario: Przestrojenie radia
- **GIVEN** połączone radio na 14 025 kHz i otwarte okno Band Map
- **WHEN** operator przestraja radio na 14 040 kHz
- **THEN** skala przesuwa się tak, że 14 040 kHz jest w środku i jest zaznaczone

#### Scenario: Brak częstotliwości
- **GIVEN** radio niepołączone i puste pole częstotliwości w New QSO
- **WHEN** użytkownik otwiera okno Band Map
- **THEN** okno informuje, że częstotliwość jest nieznana, zamiast rysować skalę

### Requirement: Spoty na skali
Spoty z bieżącego pasma SHALL być rysowane po prawej stronie skali, przy swoich częstotliwościach, ze znakiem stacji. Podpisy spotów MUST NOT nakładać się na siebie: bliskie spoty są rozsuwane, a każdy podpis jest połączony z punktem swojej częstotliwości. Spoty starsze niż 15 minut MUST być rysowane bledziej. Lewa strona skali MUST pozostać wolna na stanowiska teamu.

#### Scenario: Spoty obok siebie
- **GIVEN** spoty DL1ABC na 14 025,0 kHz i OK1XYZ na 14 025,2 kHz
- **WHEN** użytkownik patrzy na okno Band Map
- **THEN** oba znaki są czytelne, jeden pod drugim, każdy połączony ze swoją częstotliwością na skali

#### Scenario: Nowy spot
- **GIVEN** otwarte okno Band Map na paśmie 20M
- **WHEN** cluster przysyła spot na 14 030 kHz
- **THEN** spot pojawia się na skali bez działania użytkownika

### Requirement: Rozpiętość skali
Użytkownik SHALL móc zmieniać rozpiętość skali (zakres częstotliwości widoczny w oknie) kółkiem myszy, od 2 kHz do szerokości pasma. Rozpiętość MUST być zapamiętana lokalnie.

#### Scenario: Przybliżenie
- **GIVEN** skala o rozpiętości 50 kHz
- **WHEN** użytkownik obraca kółko myszy do przodu nad skalą
- **THEN** rozpiętość się zmniejsza, a moja częstotliwość pozostaje w środku

### Requirement: Kliknięcie spotu
Kliknięcie spotu na skali SHALL działać tak samo jak wybranie spotu w oknie Cluster: wypełnia New QSO danymi spotu i przestraja połączone radio.

#### Scenario: Wybranie spotu z Band Map
- **GIVEN** połączone radio i spot DL1ABC na 14 025,0 kHz w CW
- **WHEN** użytkownik klika podpis DL1ABC na skali
- **THEN** New QSO ma znak DL1ABC i częstotliwość 14 025,0 kHz, a radio stoi na 14 025,0 kHz

### Requirement: Przestrojenie kliknięciem w skalę
Kliknięcie w skalę poza spotem SHALL przestrajać połączone radio na wskazaną częstotliwość, zaokrągloną do 100 Hz, bez zmiany emisji. Gdy radio nie jest połączone, kliknięcie MUST zmieniać tylko pole częstotliwości w New QSO.

#### Scenario: Przestrojenie na wolne miejsce
- **GIVEN** połączone radio na 14 025 kHz
- **WHEN** użytkownik klika skalę na wysokości 14 031,23 kHz
- **THEN** radio przestraja się na 14 031,2 kHz, a skala przesuwa się, żeby 14 031,2 kHz było w środku

### Requirement: Nowości na Band Mapie
Podpis spotu na Band Mapie SHALL mieć kolor najmocniejszego oznaczenia nowości tego spotu w oknie Cluster: kraju, pasma, emisji albo SOTA. Czerwony ma pierwszeństwo przed pomarańczowym. Spot bez oznaczeń MUST być rysowany zwykłym kolorem.

#### Scenario: Nowy kraj na skali
- **GIVEN** log bez QSO z Japonią i otwarte okno Band Map na 20M
- **WHEN** cluster przysyła spot JA1ABC na 14 025 kHz
- **THEN** podpis JA1ABC na skali jest czerwony

#### Scenario: Pasmo zrobione, niepotwierdzone
- **GIVEN** log z niepotwierdzonym QSO z Japonią na 20M w CW, okno Band Map na 20M
- **WHEN** cluster przysyła spot JA1ABC na 14 025 kHz w CW
- **THEN** podpis JA1ABC na skali jest pomarańczowy

### Requirement: Jeden podpis na stację i emisję
Dla danego znaku i emisji Band Map SHALL pokazywać tylko najnowszy spot z bieżącego pasma. Starsze spoty tej stacji w tej samej emisji MUST NOT być rysowane, także na innej częstotliwości i także wtedy, gdy najnowszy spot jest poza widocznym zakresem skali. Spoty tej samej stacji w różnych emisjach MUST być rysowane osobno. Lista spotów w oknie Cluster MUST pozostać bez zmian.

#### Scenario: Stacja zmieniła częstotliwość
- **GIVEN** okno Band Map na 20M ze spotem DL1ABC na 14 025,0 kHz w CW
- **WHEN** cluster przysyła nowszy spot DL1ABC na 14 031,0 kHz w CW
- **THEN** skala pokazuje DL1ABC tylko na 14 031,0 kHz, a okno Cluster nadal ma oba spoty

#### Scenario: Ta sama stacja w dwóch emisjach
- **GIVEN** okno Band Map na 20M ze spotem DL1ABC na 14 025,0 kHz w CW
- **WHEN** cluster przysyła spot DL1ABC na 14 250,0 kHz w SSB
- **THEN** skala pokazuje oba spoty DL1ABC, każdy przy swojej częstotliwości

#### Scenario: Najnowszy spot poza widocznym zakresem
- **GIVEN** okno Band Map na 20M o rozpiętości 20 kHz wokół 14 025 kHz ze spotem DL1ABC na 14 025,0 kHz w CW
- **WHEN** cluster przysyła nowszy spot DL1ABC na 14 070,0 kHz w CW, poza widocznym zakresem
- **THEN** skala nie pokazuje DL1ABC na 14 025,0 kHz
