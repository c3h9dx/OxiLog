# Spec Delta

## ADDED Requirements

### Requirement: Spoty Band Mapy poza granicami
Band Mapa SHALL pomijać spoty spoza granic pasma z karty QRG i MUST NOT liczyć ich jako pominiętych podpisów. Gdy najnowszy spot stacji w danej emisji jest poza granicami, jej starsze spoty MUST NOT wracać na skalę. Po poszerzeniu granic spoty MUST pojawić się od razu. Polecenia czyszczenia MUST obejmować także spoty ukryte przez granice.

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
Gdy moja częstotliwość leży w paśmie, ale poza granicami z karty QRG, skala SHALL zatrzymać się na bliższej granicy, a znacznik MUST stać na tym krańcu skali z prawdziwą częstotliwością w opisie. Kliknięcia i skoki MUST działać dalej.

#### Scenario: Radio powyżej końca pasma
- **GIVEN** koniec 40M równy 7200, stacja DL1ABC na 7 195,0 kHz i aktywne zawody
- **WHEN** operator przestraja radio na 7 225,0 kHz
- **THEN** skala kończy się na 7200 kHz, a znacznik u góry ma opis 7 225,0 kHz
- **AND** Ctrl+↓ wybiera DL1ABC

### Requirement: Kolory Band Mapy w trybie Contest
W trybie Contest podpis stacji, która da punkty, SHALL być czerwony, a podpis stacji dającej nowy mnożnik SHALL mieć zieloną ramkę. Oznaczenia MUST być te same co w oknie Cluster, a pomarańczowy MUST NOT być używany. Ramka MUST być widoczna także przy zaznaczonym spocie i przy spocie starszym niż 15 minut, w jasnym i ciemnym wyglądzie. Podpis bez oznaczeń MUST mieć zwykły kolor.

#### Scenario: Nowy mnożnik z punktami
- **GIVEN** zawody CQ WW, stacja z Polski, bez QSO z Japonią na 20M w profilu
- **WHEN** cluster przysyła spot JA1ABC na 14 025 kHz
- **THEN** podpis JA1ABC jest czerwony i ma zieloną ramkę

#### Scenario: Stacja z punktami bez mnożnika
- **GIVEN** zawody CQ WW, stacja z Polski, w profilu Niemcy i strefa 14 na 20M, bez QSO z DL2XYZ
- **WHEN** cluster przysyła spot DL2XYZ na 14 025 kHz
- **THEN** podpis DL2XYZ jest czerwony i nie ma ramki

#### Scenario: Mnożnik bez punktów
- **GIVEN** zawody CQ WW, stacja z Polski, bez QSO z Polską na 20M w profilu
- **WHEN** cluster przysyła spot SP5XYZ na 14 025 kHz
- **THEN** podpis SP5XYZ ma zwykły kolor i zieloną ramkę

#### Scenario: Duplikat
- **GIVEN** zawody CQ WW i QSO z DL2XYZ na 20M w profilu
- **WHEN** cluster przysyła spot DL2XYZ na 14 030 kHz
- **THEN** podpis DL2XYZ ma zwykły kolor i nie ma ramki

#### Scenario: Stary i zaznaczony mnożnik
- **GIVEN** spot JA1ABC sprzed 20 minut, który da nowy mnożnik
- **WHEN** operator patrzy na skalę, a potem wybiera ten spot
- **THEN** podpis jest najpierw blady, a potem w kolorze zaznaczenia, i cały czas ma zieloną ramkę

## MODIFIED Requirements

### Requirement: Skala częstotliwości
Okno Band Map SHALL pokazywać pionową skalę częstotliwości z opisanymi podziałkami, z wyższymi częstotliwościami u góry. Skala MUST obejmować wyłącznie bieżące pasmo: nie może wychodzić poza jego początek i koniec z karty QRG, a na paśmie spoza tabeli poza granice pasma.

#### Scenario: Skala pasma 20M
- **GIVEN** moja częstotliwość 14 025 kHz
- **WHEN** użytkownik patrzy na okno Band Map
- **THEN** skala pokazuje częstotliwości z pasma 20M z podziałkami w kHz, wyższe u góry

#### Scenario: Koniec pasma z karty QRG
- **GIVEN** koniec 40M równy 7200, moja częstotliwość 7 195 kHz i rozpiętość skali 50 kHz
- **WHEN** użytkownik patrzy na okno Band Map
- **THEN** skala pokazuje 7150–7200 kHz

### Requirement: Rozpiętość skali
Użytkownik SHALL móc zmieniać rozpiętość skali (zakres częstotliwości widoczny w oknie) kółkiem myszy, od 2 kHz do szerokości pasma w granicach, w których pokazuje je skala. Rozpiętość MUST być zapamiętana lokalnie.

#### Scenario: Przybliżenie
- **GIVEN** skala o rozpiętości 50 kHz
- **WHEN** użytkownik obraca kółko myszy do przodu nad skalą
- **THEN** rozpiętość się zmniejsza, a moja częstotliwość pozostaje w środku

#### Scenario: Największe oddalenie
- **GIVEN** domyślne granice 40M
- **WHEN** użytkownik obraca kółko myszy do tyłu, aż rozpiętość przestaje rosnąć
- **THEN** skala pokazuje 7000–7200 kHz

### Requirement: Filtr emisji Band Mapy
Skala MUST pokazywać tylko spoty, których emisja należy do wybranej grupy albo jest wybraną emisją. Grupy MUST obejmować także emisje odznaczone w Ustawieniach. Spot w ogólnym SSB MUST pasować także do USB i LSB, a spot w USB albo LSB do SSB. Spot z emisją DIGI MUST pasować do grupy Cyfrowe i do każdej emisji cyfrowej. Spot bez emisji MUST pasować do każdego wyboru. Spoty niepasujące MUST NOT być liczone jako pominięte podpisy.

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

#### Scenario: Nieznana emisja cyfrowa
- **GIVEN** spot DL1ABC na 14 085,0 kHz z emisją DIGI w widocznym zakresie skali
- **WHEN** operator wybiera kolejno Cyfrowe, RTTY, CW i Fonia
- **THEN** skala pokazuje DL1ABC przy Cyfrowe i RTTY, a przy CW i Fonia nie

#### Scenario: Spot bez emisji
- **GIVEN** okno Band Map na 70CM i spot JA1ABC na 432 200,0 kHz, dla którego program nie ustalił emisji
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

### Requirement: Stacje objęte skokiem
Skok SHALL obejmować stacje z całego bieżącego pasma w granicach z karty QRG, także spoza widocznego zakresu skali. MUST pomijać spoty spoza granic, niepasujące do filtra emisji Band Mapy, wyczyszczone z Band Mapy oraz duplikaty według reguły aktywnych zawodów dla pasma i emisji spotu. Pominięte duplikaty MUST pozostać na skali.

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
