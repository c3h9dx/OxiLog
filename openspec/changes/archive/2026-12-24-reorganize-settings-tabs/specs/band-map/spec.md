# Zmiana specyfikacji

## MODIFIED Requirements

### Requirement: Skala częstotliwości
Okno Band Map SHALL pokazywać pionową skalę częstotliwości z opisanymi podziałkami, z wyższymi częstotliwościami u góry. Skala MUST obejmować wyłącznie bieżące pasmo: nie może wychodzić poza jego początek i koniec z karty Pasma i emisje, a na paśmie spoza tabeli poza granice pasma.

#### Scenario: Skala pasma 20M
- **GIVEN** moja częstotliwość 14 025 kHz
- **WHEN** użytkownik patrzy na okno Band Map
- **THEN** skala pokazuje częstotliwości z pasma 20M z podziałkami w kHz, wyższe u góry

#### Scenario: Koniec pasma z karty QRG
- **GIVEN** koniec 40M równy 7200, moja częstotliwość 7 195 kHz i rozpiętość skali 50 kHz
- **WHEN** użytkownik patrzy na okno Band Map
- **THEN** skala pokazuje 7150–7200 kHz

### Requirement: Lista emisji Band Mapy
Okno Band Map SHALL mieć nad skalą listę wyboru z dokładnie czterema pozycjami w tej kolejności: „Wszystkie emisje”, „CW”, „DIGI” i „PHONE”. Lista MUST być taka sama w trybie Standard i Contest oraz MUST NOT zależeć od karty Pasma i emisje w Ustawieniach ani od zawodów. Domyślnie MUST być wybrane „Wszystkie emisje”. Zapisany wybór spoza listy MUST oznaczać wszystkie emisje, bez utraty pozostałych ustawień.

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
- **WHEN** operator odznacza CW na karcie Pasma i emisje
- **THEN** lista Band Mapy się nie zmienia i nadal jest na niej wybrane CW

#### Scenario: Zapisana pojedyncza emisja
- **GIVEN** plik ustawień z filtrem RTTY i nazwą stanowiska RUN1
- **WHEN** operator uruchamia program i otwiera Band Map
- **THEN** wybrane są „Wszystkie emisje”, a nazwa stanowiska to nadal RUN1

### Requirement: Stacje objęte skokiem
Skok SHALL obejmować stacje z całego bieżącego pasma w granicach z karty Pasma i emisje, także spoza widocznego zakresu skali. MUST pomijać spoty spoza granic, niepasujące do filtra emisji Band Mapy, wyczyszczone z Band Mapy oraz duplikaty według reguły aktywnych zawodów dla pasma i emisji spotu. Pominięte duplikaty MUST pozostać na skali.

#### Scenario: Duplikat po drodze
- **GIVEN** zawody z regułą jednego QSO na paśmie, QSO z DL1ABC na 20M oraz stacje DL1ABC na 14 027,0 kHz i OK1XYZ na 14 031,0 kHz
- **WHEN** operator na 14 025,0 kHz naciska Ctrl+↑
- **THEN** New QSO ma znak OK1XYZ, a DL1ABC jest nadal na skali

#### Scenario: Filtr emisji
- **GIVEN** filtr Band Mapy ustawiony na CW, stacja DL1ABC w RTTY na 14 027,0 kHz i OK1XYZ w CW na 14 031,0 kHz
- **WHEN** operator na 14 025,0 kHz naciska Ctrl+↑
- **THEN** New QSO ma znak OK1XYZ

#### Scenario: Stacja poza widocznym zakresem
- **GIVEN** skala pokazująca 14 015–14 035 kHz i jedyna wyższa stacja OK1XYZ na 14 060,0 kHz
- **WHEN** operator na 14 025,0 kHz naciska Ctrl+↑
- **THEN** New QSO ma znak OK1XYZ, a skala przesuwa się do 14 060,0 kHz

#### Scenario: Stacja poza granicami pasma
- **GIVEN** koniec 40M równy 7200 i jedyna wyższa stacja K1ABC na 7 225,0 kHz
- **WHEN** operator na 7 190,0 kHz naciska Ctrl+↑
- **THEN** New QSO i częstotliwość radia się nie zmieniają

#### Scenario: Duplikat bez nazwy emisji
- **GIVEN** zawody z regułą jednego QSO na paśmie i emisji, QSO z DL1ABC na 40M w SSB oraz spot DL1ABC na 7 150,0 kHz bez nazwy emisji w komentarzu
- **WHEN** operator na 7 140,0 kHz naciska Ctrl+↑
- **THEN** skok pomija DL1ABC

### Requirement: Spoty Band Mapy poza granicami
Band Mapa SHALL pomijać spoty spoza granic pasma z karty Pasma i emisje i MUST NOT liczyć ich jako pominiętych podpisów. Gdy najnowszy spot stacji w danej emisji jest poza granicami, jej starsze spoty MUST NOT wracać na skalę. Po poszerzeniu granic spoty MUST pojawić się od razu. Polecenia czyszczenia MUST obejmować także spoty ukryte przez granice.

#### Scenario: Stacja przeszła poza granicę
- **GIVEN** koniec 40M równy 7200 i spot K1ABC na 7 150,0 kHz w SSB na skali
- **WHEN** cluster przysyła nowszy spot K1ABC na 7 225,0 kHz w SSB
- **THEN** skala nie pokazuje K1ABC ani licznika pominiętych podpisów

#### Scenario: Poszerzenie granic
- **GIVEN** spot K1ABC na 7 225,0 kHz ukryty przez koniec pasma 7200 i skala 40M o rozpiętości całego pasma
- **WHEN** użytkownik ustawia koniec 40M na 7300
- **THEN** skala od razu sięga do 7300 kHz i pokazuje K1ABC

#### Scenario: Czyszczenie spotów spoza granic
- **GIVEN** spot K1ABC na 7 225,0 kHz ukryty przez koniec pasma 7200
- **WHEN** operator wybiera „Wyczyść wszystkie pasma”, a potem ustawia koniec 40M na 7300
- **THEN** skala nie pokazuje K1ABC, a okno Cluster go pokazuje

### Requirement: Moja częstotliwość poza granicami
Gdy moja częstotliwość leży w paśmie, ale poza granicami z karty Pasma i emisje, skala SHALL zatrzymać się na bliższej granicy, a znacznik MUST stać na tym krańcu skali z prawdziwą częstotliwością w opisie. Kliknięcia i skoki MUST działać dalej.

#### Scenario: Radio powyżej końca pasma
- **GIVEN** koniec 40M równy 7200, stacja DL1ABC na 7 195,0 kHz i aktywne zawody
- **WHEN** operator przestraja radio na 7 225,0 kHz
- **THEN** skala kończy się na 7200 kHz, a znacznik u góry ma opis 7 225,0 kHz
- **AND** Ctrl+↓ wybiera DL1ABC
