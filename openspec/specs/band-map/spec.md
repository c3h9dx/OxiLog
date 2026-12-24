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
Okno Band Map SHALL pokazywać pionową skalę częstotliwości z opisanymi podziałkami, z wyższymi częstotliwościami u góry. Skala MUST obejmować wyłącznie bieżące pasmo: nie może wychodzić poza jego początek i koniec z karty Pasma i emisje, a na paśmie spoza tabeli poza granice pasma.

#### Scenario: Skala pasma 20M
- **GIVEN** moja częstotliwość 14 025 kHz
- **WHEN** użytkownik patrzy na okno Band Map
- **THEN** skala pokazuje częstotliwości z pasma 20M z podziałkami w kHz, wyższe u góry

#### Scenario: Koniec pasma z karty QRG
- **GIVEN** koniec 40M równy 7200, moja częstotliwość 7 195 kHz i rozpiętość skali 50 kHz
- **WHEN** użytkownik patrzy na okno Band Map
- **THEN** skala pokazuje 7150–7200 kHz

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
Spoty z bieżącego pasma pasujące do filtra emisji, poza wyczyszczonymi z Band Mapy, SHALL być rysowane po prawej stronie skali, przy swoich częstotliwościach, ze znakiem stacji. Podpisy spotów MUST NOT nakładać się na siebie: bliskie spoty są rozsuwane, a każdy podpis jest połączony z punktem swojej częstotliwości. Spoty starsze niż 15 minut MUST być rysowane bledziej. Lewa strona skali MUST pozostać wolna na stanowiska teamu.

#### Scenario: Spoty obok siebie
- **GIVEN** spoty DL1ABC na 14 025,0 kHz i OK1XYZ na 14 025,2 kHz
- **WHEN** użytkownik patrzy na okno Band Map
- **THEN** oba znaki są czytelne, jeden pod drugim, każdy połączony ze swoją częstotliwością na skali

#### Scenario: Nowy spot
- **GIVEN** otwarte okno Band Map na paśmie 20M, wybrane wszystkie emisje
- **WHEN** cluster przysyła spot na 14 030 kHz
- **THEN** spot pojawia się na skali bez działania użytkownika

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
Czyszczenie z menu Band Mapy SHALL dotyczyć tylko jej: okno Cluster i pozostałe okna MUST nadal korzystać ze wszystkich spotów. Wyczyszczona stacja MUST wrócić na skalę po otrzymaniu jej spotu nowszego niż wyczyszczony. Ten sam spot przysłany ponownie ani starszy spot tej stacji w tej samej emisji i paśmie MUST NOT przywracać jej na skalę, dopóki operator nie wyczyści spotów w oknie Cluster.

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

#### Scenario: Czyszczenie spotów w oknie Cluster
- **GIVEN** spot DL1ABC wyczyszczony z Band Mapy, a potem usunięty poleceniem „Wyczyść wszystkie spoty” w oknie Cluster
- **WHEN** odpowiedź na `sh/dx` przynosi ten sam spot DL1ABC
- **THEN** DL1ABC jest w oknie Cluster i na skali Band Mapy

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

### Requirement: Skok po stacjach Band Mapy
W trybie Contest z otwartym oknem Band Map pokazującym skalę Ctrl+↑ i Ctrl+↓ (Cmd+↑ i Cmd+↓ na macOS) SHALL wybierać najbliższą stację z Band Mapy o odpowiednio wyższej albo niższej częstotliwości niż bieżąca. Skok MUST wypełniać New QSO i przestrajać połączone radio tak samo jak kliknięcie stacji na skali, a kursor MUST być w polu znaku. Gdy w danym kierunku nie ma stacji, skrót MUST NOT niczego zmieniać.

#### Scenario: Skok w górę
- **GIVEN** aktywne zawody, połączone radio na 14 025,0 kHz i stacje DL1ABC na 14 027,0 kHz oraz OK1XYZ na 14 031,0 kHz w CW na Band Mapie
- **WHEN** operator naciska Ctrl+↑
- **THEN** New QSO ma znak DL1ABC, częstotliwość 14 027,0 kHz i emisję CW, a radio stoi na 14 027,0 kHz w CW

#### Scenario: Szybkie kolejne skoki
- **GIVEN** sytuacja ze scenariusza „Skok w górę”
- **WHEN** operator naciska Ctrl+↑ dwa razy, zanim program odczyta z radia nową częstotliwość
- **THEN** New QSO ma znak OK1XYZ, a radio stoi na 14 031,0 kHz

#### Scenario: Powrót w dół
- **GIVEN** skok do OK1XYZ na 14 031,0 kHz i stacja DL1ABC na 14 027,0 kHz
- **WHEN** operator naciska Ctrl+↓
- **THEN** New QSO ma znak DL1ABC, a radio stoi na 14 027,0 kHz

#### Scenario: Dwie stacje na jednej częstotliwości
- **GIVEN** stacje DL1ABC i OK1XYZ na 14 027,0 kHz oraz G4ABC na 14 031,0 kHz
- **WHEN** operator, zaczynając od 14 025,0 kHz, naciska Ctrl+↑ trzy razy
- **THEN** kolejne skoki wpisują do New QSO DL1ABC, OK1XYZ i G4ABC

#### Scenario: Koniec listy
- **GIVEN** wpisany znak OK1XYZ i brak stacji powyżej bieżącej częstotliwości na tym paśmie
- **WHEN** operator naciska Ctrl+↑
- **THEN** New QSO i częstotliwość radia się nie zmieniają

#### Scenario: Skok bez radia
- **GIVEN** sterowanie radiem wyłączone i częstotliwość 14 025,0 kHz w New QSO
- **WHEN** operator naciska Ctrl+↑
- **THEN** New QSO ma dane następnej stacji, a program nie zgłasza błędu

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

### Requirement: Skok a tryb Run
Skok do stacji SHALL przełączać New QSO na tryb S&P. Skok z trybu Run MUST zapamiętać częstotliwość i emisję Run. Gdy program nadaje komunikat CW, skok MUST przerwać go przed przestrojeniem radia. Skrót, który nie znalazł stacji, MUST NOT zmieniać trybu ani przerywać nadawania.

#### Scenario: Skok w trybie Run
- **GIVEN** tryb Run i trwające nadawanie CQ na 14 025,0 kHz oraz stacja DL1ABC na 14 027,0 kHz
- **WHEN** operator naciska Ctrl+↑
- **THEN** nadawanie się kończy, radio przestraja się na 14 027,0 kHz, a New QSO ma znak DL1ABC i tryb S&P

#### Scenario: Brak stacji w trybie Run
- **GIVEN** tryb Run, trwające nadawanie CQ i brak innych stacji na paśmie
- **WHEN** operator naciska Ctrl+↑
- **THEN** nadawanie trwa, a New QSO zostaje w trybie Run

### Requirement: Kiedy skok nie działa
Skrót skoku SHALL działać z każdego okna i każdej ramki programu, poza oknami Ustawienia i Edycja QSO. MUST NOT zmieniać New QSO ani przestrajać radia w trybie Standard, przy otwartym oknie dialogowym i przy zamkniętym oknie Band Map. W oknie Operator te same klawisze MUST nadal przesuwać wyróżnienie na liście operatorów.

#### Scenario: Skok z okna Log
- **GIVEN** aktywne zawody w trybie wielookienkowym, otwarta Band Mapa ze stacją DL1ABC powyżej bieżącej częstotliwości i aktywne okno Log
- **WHEN** operator naciska Ctrl+↑
- **THEN** New QSO ma znak DL1ABC, okno z New QSO staje się aktywne, a kursor jest w polu znaku

#### Scenario: Tryb Standard
- **GIVEN** tryb Standard, znak DL1ABC w New QSO i stacje na Band Mapie
- **WHEN** operator naciska Ctrl+↑
- **THEN** New QSO i częstotliwość radia się nie zmieniają

#### Scenario: Otwarte okno Operator
- **GIVEN** aktywne zawody, stacje na Band Mapie i otwarte okno Operator
- **WHEN** operator naciska Ctrl+↓
- **THEN** przesuwa się wyróżnienie na liście operatorów, a New QSO się nie zmienia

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

### Requirement: Kolory Band Mapy w trybie Contest
W trybie Contest podpis stacji, która da punkty, SHALL być czerwony, a podpis stacji dającej nowy mnożnik SHALL mieć zieloną ramkę. Duplikat SHALL mieć oznaczenie z wymagania „Duplikat na Band Mapie” i MUST NOT mieć ramki. Oznaczenia MUST być te same co w oknie Cluster, a pomarańczowy MUST NOT być używany. Ramka MUST być widoczna także przy zaznaczonym spocie i przy spocie starszym niż 15 minut, w jasnym i ciemnym wyglądzie. Podpis bez oznaczeń MUST mieć zwykły kolor.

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
- **THEN** podpis ma postać „DL2XYZ ✓”, jest szary i nie ma ramki

#### Scenario: Stary i zaznaczony mnożnik
- **GIVEN** spot JA1ABC sprzed 20 minut, który da nowy mnożnik
- **WHEN** operator patrzy na skalę, a potem wybiera ten spot
- **THEN** podpis jest najpierw blady, a potem w kolorze zaznaczenia, i cały czas ma zieloną ramkę

### Requirement: Duplikat na Band Mapie
W trybie Contest podpis duplikatu według reguły aktywnych zawodów SHALL być szary i mieć „✓” za znakiem stacji. Oznaczenie MUST dotyczyć tych samych stacji, które pomija skok po stacjach, i MUST zmieniać się po zapisie, edycji i usunięciu QSO bez nowego spotu. „✓” MUST być widoczne także przy spocie zaznaczonym i starszym niż 15 minut. W trybie Standard Band Mapa MUST NOT używać tego oznaczenia.

#### Scenario: Ta sama stacja na innym paśmie
- **GIVEN** zawody CQ WW i QSO z DL2XYZ tylko na 20M w profilu
- **WHEN** cluster przysyła spot DL2XYZ na 7 025 kHz
- **THEN** podpis DL2XYZ na 40M nie jest szary i nie ma „✓”

#### Scenario: Stacja bez punktów spoza logu
- **GIVEN** zawody SP DX Contest, stacja z Polski, bez QSO z SP5XYZ w profilu
- **WHEN** cluster przysyła spot SP5XYZ na 7 165 kHz
- **THEN** podpis SP5XYZ ma zwykły kolor i nie ma „✓”

#### Scenario: Oznaczenie po zapisie i usunięciu QSO
- **GIVEN** czerwony podpis DL2XYZ na Band Mapie
- **WHEN** operator zapisuje QSO z DL2XYZ, a potem je usuwa
- **THEN** po zapisie podpis jest szary z „✓”, a po usunięciu znowu czerwony, bez nowego spotu

#### Scenario: Stary i zaznaczony duplikat
- **GIVEN** spot DL2XYZ sprzed 20 minut, który jest duplikatem
- **WHEN** operator patrzy na skalę, a potem wybiera ten spot
- **THEN** podpis jest najpierw blady, a potem w kolorze zaznaczenia, i cały czas ma „✓”

#### Scenario: Tryb Standard
- **GIVEN** tryb Standard i QSO z DL2XYZ na 20M w logu
- **WHEN** cluster przysyła spot DL2XYZ na 14 030 kHz
- **THEN** podpis ma kolor według nowości DXCC i nie ma „✓”
