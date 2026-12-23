# Spec Delta

## ADDED Requirements

### Requirement: Łączności podmiotu z tabeli dyplomu
W szczegółach DXCC, WAZ, WAC, WAS, SOTA, POTA, WWFF i IOTA kliknięcie opisu zrobionego podmiotu (kolumny przed pasmami) SHALL otwierać okno Łączności dyplomu ze wszystkimi QSO tego podmiotu. Dwuklik na literach w kolumnie pasma SHALL otwierać je z QSO podmiotu na tym paśmie. Podmiot bez łączności, komórka „.”, pojedyncze kliknięcie liter i podsumowanie MUST NOT otwierać okna. Nad miejscem, które można kliknąć, kursor MUST mieć kształt wskazania.

#### Scenario: Kliknięcie kraju
- **GIVEN** szczegóły DXCC ze zrobionym krajem 1A
- **WHEN** operator klika prefiks albo nazwę 1A
- **THEN** otwiera się okno Łączności dyplomu ze wszystkimi QSO z 1A

#### Scenario: Dwuklik na literach pasma
- **GIVEN** szczegóły DXCC z literami „CD” w kolumnie 20M kraju 1A
- **WHEN** operator klika dwukrotnie te litery
- **THEN** okno pokazuje QSO z 1A na 20M, w CW i w emisjach cyfrowych

#### Scenario: Referencja SOTA
- **GIVEN** szczegóły SOTA ze szczytem SP/BZ-001 zrobionym na 20M i 40M
- **WHEN** operator klika dwukrotnie litery w kolumnie 40M tego szczytu
- **THEN** okno pokazuje QSO z SP/BZ-001 na 40M

#### Scenario: Podmiot bez łączności
- **GIVEN** szczegóły DXCC z krajem Bouvet bez łączności
- **WHEN** operator klika Bouvet albo „.” w kolumnie 20M
- **THEN** okno Łączności dyplomu się nie otwiera

#### Scenario: Podmiot niewidoczny w wybranej grupie emisji
- **GIVEN** kraj 1A zrobiony tylko emisją FT8 i wybrana grupa CW
- **WHEN** operator klika nazwę 1A
- **THEN** okno pokazuje QSO w FT8

### Requirement: Łączności lokatora VUCC
Dwuklik na zrobionym lokatorze, na mapie albo na liście lokatorów wybranej kategorii VUCC, SHALL otwierać okno Łączności dyplomu z QSO tego lokatora w tej kategorii.

#### Scenario: Lokator na mapie
- **GIVEN** szczegóły VUCC z kategorią 144 MHz i zrobionym lokatorem JO90
- **WHEN** operator klika dwukrotnie JO90 na mapie
- **THEN** okno pokazuje QSO z JO90 na 2M

#### Scenario: Lokator na liście
- **GIVEN** szczegóły VUCC z kategorią 432 MHz i zrobionym lokatorem JN48
- **WHEN** operator klika dwukrotnie JN48 na liście pod mapą
- **THEN** okno pokazuje QSO z JN48 na 70CM

#### Scenario: Przesunięcie mapy
- **WHEN** operator przeciąga mapę, zaczynając na zrobionym lokatorze
- **THEN** mapa się przesuwa, a okno Łączności dyplomu się nie otwiera

## MODIFIED Requirements

### Requirement: Widok mapy lokatorów VUCC
Domyślny widok mapy lokatorów VUCC MUST obejmować wszystkie zrobione lokatory kategorii. Operator SHALL móc przybliżać i oddalać mapę kółkiem myszy, przesuwać ją przeciąganiem i dwuklikiem poza zrobionymi lokatorami wrócić do domyślnego widoku. Przy największym powiększeniu mapa MUST mieścić siatkę 3 × 3 pól dwuznakowych (60° × 30°). Mapa SHALL podpisywać pola dwuznakowe i podawać nazwę lokatora pod kursorem.

#### Scenario: Przybliżenie
- **WHEN** operator obraca kółko myszy do przodu nad mapą
- **THEN** mapa się przybliża, a miejsce pod kursorem zostaje pod kursorem

#### Scenario: Największe powiększenie
- **WHEN** operator przybliża mapę kółkiem do oporu
- **THEN** mapa pokazuje obszar 3 × 3 podpisanych pól dwuznakowych i dalej się nie przybliża

#### Scenario: Powrót do całości
- **GIVEN** przybliżona i przesunięta mapa
- **WHEN** operator klika ją dwukrotnie poza zrobionymi lokatorami
- **THEN** mapa znów obejmuje wszystkie zrobione lokatory kategorii

#### Scenario: Zmiana kategorii
- **GIVEN** mapa kategorii 144 MHz przybliżona przez operatora
- **WHEN** operator wybiera kategorię 432 MHz
- **THEN** mapa obejmuje wszystkie zrobione lokatory na 432 MHz

#### Scenario: Dwuklik na zrobionym lokatorze
- **GIVEN** przybliżona i przesunięta mapa ze zrobionym lokatorem JO90
- **WHEN** operator klika dwukrotnie JO90
- **THEN** widok mapy się nie zmienia
