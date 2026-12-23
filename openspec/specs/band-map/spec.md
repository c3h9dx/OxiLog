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

### Requirement: Lista emisji Band Mapy
Okno Band Map SHALL mieć nad skalą listę wyboru emisji z pozycjami: wszystkie emisje, grupy Fonia i Cyfrowe, emisje zaznaczone na karcie Emisje w Ustawieniach oraz w trybie Contest emisje zawodów. Pozycja wszystkich emisji i obie grupy MUST być na liście zawsze. Domyślnie MUST być wybrane wszystkie emisje. Gdy operator odznaczy w Ustawieniach emisję wybraną na Band Mapie, wybór MUST wrócić do wszystkich emisji.

#### Scenario: Pierwsze otwarcie
- **GIVEN** ustawienia bez zapisanego wyboru emisji i znana częstotliwość na 20M
- **WHEN** operator otwiera okno Band Map
- **THEN** nad skalą jest lista z wybraną pozycją „Wszystkie emisje”, a skala pokazuje spoty we wszystkich emisjach

#### Scenario: Odznaczenie wybranej emisji
- **GIVEN** tryb Standard i wybrana na Band Mapie emisja FT4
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
Skok SHALL obejmować stacje z całego bieżącego pasma, także spoza widocznego zakresu skali. MUST pomijać spoty niepasujące do filtra emisji Band Mapy, wyczyszczone z Band Mapy oraz duplikaty według reguły aktywnych zawodów dla pasma i emisji spotu. Pominięte duplikaty MUST pozostać na skali.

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

### Requirement: Emisje zawodów na liście Band Mapy
W trybie Contest lista emisji Band Mapy SHALL zawierać także emisje z definicji aktywnych zawodów niezaznaczone na karcie Emisje. Wybrana emisja ogólna MUST obejmować spoty w jej podtrybach. Po zmianie zawodów albo wyjściu z trybu Contest wybór, którego nie ma już na liście, MUST wrócić do wszystkich emisji.

#### Scenario: PSK w PGA-DIGI
- **GIVEN** aktywne zawody PGA-DIGI i spoty na 80M w PSK31, RTTY i CW
- **WHEN** operator wybiera na Band Mapie PSK
- **THEN** skala pokazuje spot w PSK31, a nie pokazuje spotów w RTTY i CW

#### Scenario: Wyjście z zawodów
- **GIVEN** aktywne zawody PGA-DIGI i filtr ustawiony na PSK
- **WHEN** operator przełącza program na tryb Standard
- **THEN** lista Band Mapy nie ma pozycji PSK i pokazuje wybrane „Wszystkie emisje”, także po powrocie do zawodów

#### Scenario: Ponowne uruchomienie w zawodach
- **GIVEN** aktywne zawody PGA-DIGI i filtr ustawiony na PSK
- **WHEN** operator zamyka i uruchamia program, a program wraca do tych zawodów
- **THEN** filtr nadal pokazuje PSK
