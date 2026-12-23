# Spec Delta

## ADDED Requirements

### Requirement: Częstotliwości FT8 i FT4 spotów
Spot bez podanej emisji, leżący od typowej częstotliwości radia dla FT8 albo FT4 do 3 kHz powyżej, SHALL dostać tę emisję, także w segmencie fonii. Gdy pasuje kilka częstotliwości, MUST decydować najwyższa z nich, która nie przekracza częstotliwości spotu.

#### Scenario: FT8 w segmencie fonii
- **GIVEN** domyślne granice pasm
- **WHEN** serwer przysyła spot na 7 074,0 kHz bez nazwy emisji w komentarzu
- **THEN** spot ma emisję FT8

#### Scenario: Sąsiednie częstotliwości FT8 i FT4
- **WHEN** serwer przysyła bez nazwy emisji w komentarzu spoty na 3 574,0 kHz i 3 575,5 kHz
- **THEN** pierwszy ma emisję FT8, a drugi FT4

#### Scenario: Komentarz ważniejszy od częstotliwości
- **WHEN** serwer przysyła spot na 7 075,0 kHz z komentarzem „SSB 59”
- **THEN** spot ma emisję SSB

### Requirement: Emisja spotu z segmentu pasma
Spot, którego emisji nie podaje komentarz, WSJT-X ani typowa częstotliwość FT8 lub FT4, SHALL dostać emisję z segmentu pasma na karcie QRG: CW, DIGI dla segmentu cyfrowego albo SSB dla fonii. Częstotliwość na granicy segmentów MUST należeć do wyższego niepustego segmentu, a koniec pasma do ostatniego niepustego. DIGI oznacza nieznaną emisję cyfrową. Zmiana granic MUST od razu zmieniać emisję spotów z listy.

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
Okno Cluster SHALL ukrywać spoty z częstotliwością poza granicami pasma z karty QRG, niezależnie od źródła. Spot dokładnie na początku albo końcu pasma MUST być widoczny. Ukryty spot MUST pozostać na liście programu do wygaśnięcia i pojawić się od razu po poszerzeniu granic. Spoty z pasm spoza tabeli MUST być widoczne zawsze.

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

### Requirement: Punkty spotu
W trybie Contest stacja SHALL być oznaczona jako dająca punkty, gdy nie jest duplikatem według reguły zawodów dla pasma i emisji spotu, zawody dopuszczają tę łączność, a punktacja z definicji daje dla niej więcej niż 0 punktów. Gdy punktów nie da się ustalić, stacja spełniająca pozostałe warunki MUST być oznaczona jako dająca punkty.

#### Scenario: Własny kraj bez punktów
- **GIVEN** zawody CQ WW, stacja z Polski, w profilu zaliczona Polska i strefa 15 na 20M, bez QSO z SP5XYZ
- **WHEN** cluster przysyła spot SP5XYZ na 14 025 kHz
- **THEN** SP5XYZ nie ma żadnego oznaczenia

#### Scenario: Definicja bez punktacji
- **GIVEN** zawody, których definicja nie ma punktacji, bez QSO z DL1ABC
- **WHEN** cluster przysyła spot DL1ABC na dozwolonym paśmie i w dozwolonej emisji
- **THEN** DL1ABC jest oznaczony jako stacja dająca punkty

#### Scenario: Punkty zależne od nieznanej wymiany
- **GIVEN** zawody IARU HF i spot stacji, której odebrana wymiana nie jest znana
- **WHEN** punktów nie da się ustalić bez tej wymiany
- **THEN** stacja jest oznaczona jako dająca punkty

## MODIFIED Requirements

### Requirement: Emisja spotu
Program SHALL ustalać emisję spotu z komentarza, gdy zawiera nazwę emisji (na przykład CW, SSB, FT8, FT4, RTTY), a w przeciwnym razie z częstotliwości: najpierw według typowych częstotliwości FT8 i FT4, potem według segmentu pasma z karty QRG. Gdy żadna z reguł nie daje emisji, emisja spotu MUST być pusta.

#### Scenario: FT8 z komentarza
- **WHEN** serwer przysyła spot na 14074,0 kHz z komentarzem „FT8 -12dB”
- **THEN** spot ma emisję FT8

#### Scenario: Emisja z części pasma
- **WHEN** serwer przysyła spot na 14205,0 kHz bez nazwy emisji w komentarzu
- **THEN** spot ma emisję SSB

#### Scenario: Pasmo spoza tabeli QRG
- **WHEN** serwer przysyła spot na 432 200,0 kHz bez nazwy emisji w komentarzu
- **THEN** emisja spotu jest pusta

### Requirement: Spot do New QSO
Dwukrotne kliknięcie spotu (albo Enter na wybranym spocie) SHALL wpisać do New QSO znak, częstotliwość, pasmo, emisję (gdy znana) i referencję SOTA (gdy jest), czyszcząc pozostałe pola łączności. Gdy radio jest połączone, program MUST przestroić je na częstotliwość i emisję spotu. Spot z emisją DIGI MUST NOT zmieniać emisji w New QSO ani w radiu.

#### Scenario: Dwuklik w spot SOTA
- **GIVEN** połączone radio i spot OK1ABC/P, 14062,0 kHz, CW, OK/KR-001
- **WHEN** użytkownik klika spot dwukrotnie
- **THEN** New QSO ma znak OK1ABC/P, częstotliwość 14062,0 kHz, pasmo 20M, emisję CW i referencję SOTA korespondenta OK/KR-001, a radio stoi na 14 062,0 kHz w CW

#### Scenario: Dwuklik bez radia
- **GIVEN** sterowanie radiem wyłączone
- **WHEN** użytkownik klika spot dwukrotnie
- **THEN** pola New QSO są wypełnione, a program nie zgłasza błędu

#### Scenario: Spot z emisją DIGI
- **GIVEN** połączone radio, emisja RTTY w New QSO i spot DL1ABC na 14 085,0 kHz z emisją DIGI
- **WHEN** użytkownik klika spot dwukrotnie
- **THEN** New QSO ma znak DL1ABC, częstotliwość 14 085,0 kHz i emisję RTTY, a radio zmienia tylko częstotliwość

### Requirement: Oznaczenia spotów w trybie Contest
W trybie Contest okno Cluster SHALL zamiast oznaczeń nowości DXCC wyróżniać komórkę znaku, gdy stacja da punkty w aktywnym profilu zawodów, a cały wiersz, gdy łączność da nowy mnożnik. Oba oznaczenia MUST być niezależne: mnożnik wart 0 punktów wyróżnia tylko wiersz. Band Map SHALL używać tych samych oznaczeń: koloru podpisu dla punktów i ramki dla mnożnika.

#### Scenario: Nowa stacja bez mnożnika
- **GIVEN** zawody CQ WW, w profilu QSO z Niemcami i strefą 14 na 20M, bez QSO z DL2XYZ
- **WHEN** cluster przysyła spot DL2XYZ na 14 025 kHz
- **THEN** komórka znaku jest wyróżniona, a wiersz nie

#### Scenario: Nowy mnożnik
- **GIVEN** zawody CQ WW, bez QSO z Japonią na 20M w profilu
- **WHEN** cluster przysyła spot JA1ABC na 14 025 kHz
- **THEN** cały wiersz jest wyróżniony

#### Scenario: Duplikat
- **GIVEN** zawody CQ WW, w profilu QSO z DL2XYZ na 20M
- **WHEN** cluster przysyła spot DL2XYZ na 14 030 kHz
- **THEN** ani znak, ani wiersz nie są wyróżnione

#### Scenario: Mnożnik bez punktów
- **GIVEN** zawody CQ WW, stacja z Polski, bez QSO z Polską na 20M w profilu
- **WHEN** cluster przysyła spot SP5XYZ na 14 025 kHz
- **THEN** wiersz jest wyróżniony, a znak ma zwykły kolor tekstu

### Requirement: Tło oznaczeń spotów
W trybie Standard oznaczenia nowości SHALL wyróżniać tekst bez zmiany tła. W trybie Contest oznaczenie stacji dającej punkty SHALL zmieniać kolor tekstu znaku DX na czerwony, a nowy mnożnik SHALL zmieniać tło całego wiersza na zielone. Tło pozostałych spotów MUST wynikać ze zwykłego stylu tabeli i zaznaczenia. Zaznaczenie wiersza z mnożnikiem MUST pozostawać widoczne razem z oznaczeniem mnożnika.

#### Scenario: Oznaczenie nowości w trybie Standard
- **GIVEN** spot oznaczony jako nowy kraj DXCC albo nowa referencja SOTA
- **WHEN** operator przegląda tabelę w trybie Standard i zaznacza ten spot
- **THEN** oznaczenie nowości dotyczy tekstu, a tło reaguje na zaznaczenie tak jak dla zwykłego spotu

#### Scenario: Nowa stacja bez nowego mnożnika w trybie Contest
- **GIVEN** aktywny profil zawodów i spot nowej stacji, która da punkty, bez nowego mnożnika
- **WHEN** operator przegląda tabelę w trybie Contest
- **THEN** znak DX ma czerwony tekst, a wiersz ma zwykłe tło

#### Scenario: Zaznaczenie nowego mnożnika w trybie Contest
- **GIVEN** aktywny profil zawodów i spot, który da nowy mnożnik
- **WHEN** operator zaznacza spot w tabeli
- **THEN** cały wiersz ma tło oznaczające mnożnik, a zaznaczenie jest widoczne

#### Scenario: Zapis QSO z mnożnikiem
- **GIVEN** spot z tłem oznaczającym nowy mnożnik w aktywnym profilu zawodów
- **WHEN** operator zapisuje QSO, które zalicza ten mnożnik
- **THEN** wiersz traci tło mnożnika po ponownej ocenie spotu
