# Zmiana specyfikacji

## MODIFIED Requirements

### Requirement: Emisja spotu
Program SHALL ustalać emisję spotu z komentarza, gdy zawiera nazwę emisji (na przykład CW, SSB, FT8, FT4, RTTY), a w przeciwnym razie z częstotliwości: najpierw według typowych częstotliwości FT8 i FT4, potem według segmentu pasma z karty Pasma i emisje. Gdy żadna z reguł nie daje emisji, emisja spotu MUST być pusta.

#### Scenario: FT8 z komentarza
- **WHEN** serwer przysyła spot na 14074,0 kHz z komentarzem „FT8 -12dB”
- **THEN** spot ma emisję FT8

#### Scenario: Emisja z części pasma
- **WHEN** serwer przysyła spot na 14205,0 kHz bez nazwy emisji w komentarzu
- **THEN** spot ma emisję SSB

#### Scenario: Pasmo spoza tabeli QRG
- **WHEN** serwer przysyła spot na 432 200,0 kHz bez nazwy emisji w komentarzu
- **THEN** emisja spotu jest pusta

### Requirement: Emisja spotu z segmentu pasma
Spot, którego emisji nie podaje komentarz, WSJT-X ani typowa częstotliwość FT8 lub FT4, SHALL dostać emisję z segmentu pasma na karcie Pasma i emisje: CW, DIGI dla segmentu cyfrowego albo SSB dla fonii. Częstotliwość na granicy segmentów MUST należeć do wyższego niepustego segmentu, a koniec pasma do ostatniego niepustego. DIGI oznacza nieznaną emisję cyfrową. Zmiana granic MUST od razu zmieniać emisję spotów z listy.

#### Scenario: Trzy segmenty
- **GIVEN** domyślne granice pasm
- **WHEN** serwer przysyła bez nazwy emisji w komentarzu spoty na 7 039,9 kHz, 7 040,0 kHz i 7 060,0 kHz
- **THEN** mają kolejno emisje CW, DIGI i SSB

#### Scenario: Pusty segment
- **GIVEN** domyślne granice 30M bez segmentu fonii
- **WHEN** serwer przysyła spot na 10 150,0 kHz bez nazwy emisji w komentarzu
- **THEN** spot ma emisję DIGI

#### Scenario: Duplikat na częstotliwości bez nazwy emisji
- **GIVEN** zawody SP DX z regułą jednego QSO na paśmie i emisji, QSO z DL1ABC na 40M w SSB
- **WHEN** serwer przysyła spot DL1ABC na 7 199,0 kHz bez nazwy emisji w komentarzu
- **THEN** znak DL1ABC nie jest wyróżniony, a skok po stacjach Band Mapy go pomija

#### Scenario: Emisja cyfrowa w zawodach
- **GIVEN** zawody dopuszczające tylko RTTY, bez QSO z DL1ABC
- **WHEN** serwer przysyła spot DL1ABC na 14 085,0 kHz bez nazwy emisji w komentarzu
- **THEN** spot ma emisję DIGI i jest oznaczony jak nowa stacja w RTTY

### Requirement: Spoty poza granicami pasm
Okno Cluster SHALL ukrywać spoty z częstotliwością poza granicami pasma z karty Pasma i emisje, niezależnie od źródła. Spot dokładnie na początku albo końcu pasma MUST być widoczny. Ukryty spot MUST pozostać na liście programu do wygaśnięcia i pojawić się od razu po poszerzeniu granic. Spoty z pasm spoza tabeli MUST być widoczne zawsze.

#### Scenario: Spot powyżej końca pasma
- **GIVEN** domyślne granice 40M z końcem 7200
- **WHEN** serwer przysyła spoty na 7 200,0 kHz i 7 225,0 kHz
- **THEN** okno Cluster pokazuje tylko spot na 7 200,0 kHz

#### Scenario: Poszerzenie granic
- **GIVEN** spot K1ABC na 7 225,0 kHz sprzed 10 minut, ukryty przez koniec pasma 7200
- **WHEN** użytkownik ustawia koniec 40M na 7300
- **THEN** K1ABC jest od razu w oknie Cluster

#### Scenario: Zawężenie granic
- **GIVEN** spot DL1ABC na 3 790,0 kHz widoczny w oknie Cluster
- **WHEN** użytkownik ustawia koniec 80M na 3775
- **THEN** DL1ABC znika z okna Cluster
