# awards Specification

## Purpose

Okno Dyplomy podsumowuje postęp w programach dyplomowych (DXCC, SOTA) na podstawie QSO zapisanych w logu: które podmioty są zrobione i potwierdzone, na jakich pasmach i w jakich grupach emisji.

## Requirements

### Requirement: Okno Dyplomy
Program SHALL udostępniać okno „Dyplomy”, dostępne przy otwartym logu. Okno MUST być zawsze osobnym oknem systemowym, także w trybie jednookienkowym. Po lewej stronie okno SHALL pokazywać listę dyplomów (DXCC, WAZ, WAC, WAS, VUCC, SOTA, POTA, WWFF, IOTA) z liczbą zrobionych podmiotów, a dla dyplomów o znanej liczbie podmiotów w postaci „zrobione / wszystkie”. Po prawej SHALL pokazywać szczegóły dyplomu wybranego na liście.

#### Scenario: Okno w trybie jednookienkowym
- **GIVEN** program działa w trybie jednookienkowym z otwartym logiem
- **WHEN** operator wybiera Dyplomy → Dyplomy
- **THEN** okno Dyplomy otwiera się jako osobne okno systemowe, a nie jako ramka okna głównego

#### Scenario: Wybór dyplomu
- **GIVEN** otwarte okno Dyplomy pokazuje szczegóły DXCC
- **WHEN** operator wybiera na liście SOTA
- **THEN** prawa strona okna pokazuje szczegóły SOTA

#### Scenario: Liczniki na liście
- **GIVEN** log ma QSO z 287 krajami DXCC z listy 340 krajów, z 38 strefami CQ, 6 kontynentami, 47 stanami USA i 412 szczytami SOTA
- **WHEN** operator otwiera okno Dyplomy
- **THEN** lista pokazuje DXCC „287 / 340”, WAZ „38 / 40”, WAC „6 / 6”, WAS „47 / 50” i SOTA „412”

#### Scenario: Kolejność dyplomów
- **WHEN** operator otwiera okno Dyplomy
- **THEN** lista po lewej ma kolejno DXCC, WAZ, WAC, WAS, VUCC, SOTA, POTA, WWFF i IOTA

### Requirement: Menu Dyplomy
Program SHALL mieć menu „Dyplomy” położone między menu Contest a Okno. Menu SHALL mieć pozycje „Dyplomy” i „Eksportuj SOTA CSV…”, obie aktywne przy otwartym logu. Pozycja Dyplomy MUST otwierać okno Dyplomy albo przenosić je na wierzch, nigdy go nie zamykać, i MUST NOT mieć znacznika otwarcia. Pozycja Eksportuj SOTA CSV… MUST otwierać eksport SOTA.

#### Scenario: Ponowny wybór z menu
- **GIVEN** okno Dyplomy jest otwarte
- **WHEN** operator ponownie wybiera Dyplomy → Dyplomy
- **THEN** okno pozostaje otwarte i przechodzi na wierzch

#### Scenario: Bez logu
- **GIVEN** żaden log nie jest otwarty
- **WHEN** operator rozwija menu Dyplomy
- **THEN** pozycje Dyplomy i Eksportuj SOTA CSV… są nieaktywne

#### Scenario: Eksport SOTA z menu
- **GIVEN** otwarty log
- **WHEN** operator wybiera Dyplomy → Eksportuj SOTA CSV…
- **THEN** otwiera się okno wyboru zakresu eksportu SOTA

### Requirement: Potwierdzenie w dyplomach
Podmiot SHALL liczyć się w dyplomie jako potwierdzony, gdy co najmniej jedno pasujące QSO ma potwierdzenie uznawane przez ten dyplom. WAZ MUST uznawać LoTW, kartę QSL i eQSL. Pozostałe dyplomy (DXCC, WAC, WAS, VUCC, SOTA, POTA, WWFF, IOTA) MUST uznawać tylko LoTW i kartę QSL. Ustawienie eQSL okna DXCC MUST NOT wpływać na dyplomy.

#### Scenario: Tylko eQSL
- **GIVEN** jedyne QSO z Monako ma potwierdzenie eQSL, a w oknie DXCC włączone jest liczenie eQSL
- **WHEN** operator otwiera szczegóły DXCC w oknie Dyplomy
- **THEN** Monako jest zrobione, ale niepotwierdzone

#### Scenario: Karta QSL
- **GIVEN** QSO z Monako na 40M ma potwierdzenie kartą QSL
- **WHEN** operator otwiera szczegóły DXCC
- **THEN** Monako na 40M jest potwierdzone

#### Scenario: eQSL w WAZ
- **GIVEN** jedyne QSO ze strefą CQ 14 na 20M w CW ma potwierdzenie eQSL
- **WHEN** operator otwiera szczegóły WAZ i szczegóły DXCC
- **THEN** strefa 14 jest potwierdzona na 20M w WAZ, a kraj tego QSO jest w DXCC tylko zrobiony

### Requirement: Kolumny pasm dyplomu
Tabele dyplomów DXCC, WAZ, WAC, WAS, SOTA, POTA, WWFF i IOTA SHALL mieć kolumnę dla każdego pasma ze stałego zestawu dyplomu: DXCC, WAZ, WAC, WAS i IOTA od 160M do 6M, SOTA, POTA i WWFF od 160M do 70CM. Gdy w logu są łączności liczone w dyplomie na pasmach spoza zestawu, tabele MUST mieć także ich kolumny. Kolumny MUST być ułożone w kolejności pasm od najdłuższej fali.

#### Scenario: Pasmo spoza zestawu
- **GIVEN** log ma QSO z krajem DXCC na 2M
- **WHEN** operator otwiera szczegóły DXCC
- **THEN** tabela ma kolumny od 160M do 6M i kolumnę 2M po 6M

#### Scenario: Puste pasmo z zestawu
- **GIVEN** log nie ma żadnego QSO na 60M
- **WHEN** operator otwiera szczegóły DXCC
- **THEN** tabela ma kolumnę 60M z pustymi komórkami

#### Scenario: Zestaw pasm IOTA
- **GIVEN** log ma QSO z wyspą EU-005 tylko na 20M
- **WHEN** operator otwiera szczegóły IOTA
- **THEN** tabela ma kolumny od 160M do 6M i nie ma kolumny 2M

#### Scenario: Zestaw pasm WAS
- **GIVEN** log ma QSO ze stanem NY tylko na 20M
- **WHEN** operator otwiera szczegóły WAS
- **THEN** tabela ma kolumny od 160M do 6M

### Requirement: Lista krajów DXCC
Szczegóły DXCC SHALL pokazywać tabelę wszystkich aktualnych krajów z listy krajów programu, posortowaną po prefiksie, z kolumnami Prefiks, Kraj i Kontynent. Kraje spoza aktualnej listy (usunięte) MUST NOT być pokazywane ani liczone. W nagłówku SHALL być liczba zrobionych i potwierdzonych krajów oraz liczba wszystkich krajów listy.

#### Scenario: Kraj bez łączności
- **GIVEN** log nie ma QSO z Bouvet
- **WHEN** operator otwiera szczegóły DXCC
- **THEN** tabela ma wiersz Bouvet z pustymi komórkami pasm

#### Scenario: Usunięty kraj
- **GIVEN** log ma QSO z numerem DXCC usuniętego kraju
- **WHEN** operator otwiera szczegóły DXCC
- **THEN** tabela nie ma wiersza tego kraju, a liczniki go nie uwzględniają

### Requirement: Macierz pasm DXCC
Komórka pasma w wierszu kraju SHALL zawierać litery grup emisji łączności z tym krajem na tym paśmie: C (CW), D (Data), P (Phone), w kolejności C, D, P. Każda litera MUST mieć kolor potwierdzonego, gdy kraj jest potwierdzony na tym paśmie w tej grupie, a w przeciwnym razie kolor zrobionego. Komórka bez łączności MUST pokazywać „.”. Przełącznik grupy emisji Mix / CW / Fonia / Cyfr. SHALL ograniczać komórki do liter wybranej grupy; Mix pokazuje wszystkie litery.

#### Scenario: Litery grup w komórce
- **GIVEN** Monako jest zrobione na 20M emisjami CW i FT8, a QSO w CW ma potwierdzenie kartą QSL
- **WHEN** operator otwiera szczegóły DXCC przy grupie Mix
- **THEN** komórka Monako na 20M pokazuje „C” w kolorze potwierdzonego i „D” w kolorze zrobionego

#### Scenario: Grupa emisji
- **GIVEN** Monako jest zrobione na 20M tylko emisją FT8
- **WHEN** operator wybiera grupę CW
- **THEN** komórka Monako na 20M pokazuje „.”, a po wybraniu Cyfr. albo Mix pokazuje „D”

### Requirement: Filtry listy DXCC
Szczegóły DXCC SHALL mieć opcję ukrycia nierobionych krajów i pole szukania. Ukrycie MUST pokazywać tylko kraje mające co najmniej jedną komórkę inną niż „.” przy bieżącej grupie emisji. Szukanie MUST pokazywać tylko kraje, których prefiks albo nazwa zawiera wpisany tekst, bez względu na wielkość liter.

#### Scenario: Ukrycie nierobionych
- **GIVEN** log nie ma QSO z Bouvet
- **WHEN** operator zaznacza ukrycie nierobionych krajów
- **THEN** tabela nie ma wiersza Bouvet

#### Scenario: Ukrycie przy grupie emisji
- **GIVEN** Monako jest zrobione tylko emisją FT8, a opcja ukrycia nierobionych jest zaznaczona
- **WHEN** operator wybiera grupę CW
- **THEN** tabela nie ma wiersza Monako

#### Scenario: Szukanie
- **WHEN** operator wpisuje „mon”
- **THEN** tabela pokazuje wiersz Monako i nie pokazuje Mauritiusa

### Requirement: Podsumowanie DXCC
Pod tabelą krajów SHALL być podsumowanie z wierszami CW wkd, CW cfd, Data wkd, Data cfd, Phone wkd, Phone cfd, Mix wkd i Mix cfd. Komórka pasma MUST pokazywać liczbę różnych krajów zrobionych (wkd) albo potwierdzonych (cfd) na tym paśmie w danej grupie. Kolumna Razem MUST pokazywać liczbę różnych krajów grupy na wszystkich pasmach. Podsumowanie MUST NOT zależeć od filtrów tabeli.

#### Scenario: Kraj na kilku pasmach
- **GIVEN** jedyne QSO w logu to Monako CW na 40M i Monako CW na 20M, oba niepotwierdzone
- **WHEN** operator otwiera szczegóły DXCC
- **THEN** wiersz CW wkd ma 1 na 40M, 1 na 20M i 1 w kolumnie Razem, a wiersz CW cfd ma same zera

#### Scenario: Niezależność od filtrów
- **GIVEN** szczegóły DXCC pokazują podsumowanie
- **WHEN** operator zmienia grupę emisji, ukrywa nierobione kraje albo wpisuje tekst szukania
- **THEN** liczby podsumowania się nie zmieniają

### Requirement: Lista referencji
Szczegóły dyplomów referencyjnych (SOTA, POTA, WWFF, IOTA) SHALL pokazywać tylko referencje dyplomu, z którymi jest co najmniej jedno QSO, posortowane po referencji. Kolumny to Referencja, QSO (liczba łączności), Pierwsza (data pierwszego QSO) i kolumny pasm. Komórka pasma MUST zawierać litery grup emisji łączności na tym paśmie: C (CW), D (Data), P (Phone), w kolejności C, D, P i w kolorach stanu jak symbole macierzy DXCC; „.” oznacza brak QSO. Pole szukania MUST filtrować po referencji.

#### Scenario: Szczyt w dwóch emisjach
- **GIVEN** log ma QSO z SP/BZ-001 na 20M emisją CW, na 20M emisją SSB i na 40M emisją CW, z których najwcześniejsze było 2025-06-14
- **WHEN** operator otwiera szczegóły SOTA
- **THEN** wiersz SP/BZ-001 ma 3 QSO, datę 2025-06-14, „CP” na 20M i „C” na 40M

#### Scenario: Wielkość liter referencji
- **GIVEN** log ma QSO z referencjami „sp/bz-001” i „SP/BZ-001”
- **WHEN** operator otwiera szczegóły SOTA
- **THEN** tabela ma jeden wiersz SP/BZ-001 z oboma QSO

#### Scenario: Kolor litery
- **GIVEN** QSO z SP/BZ-001 na 20M w CW ma potwierdzenie kartą QSL, a QSO w SSB tylko eQSL
- **WHEN** operator otwiera szczegóły SOTA
- **THEN** litera „C” na 20M ma kolor potwierdzonego, a „P” kolor zrobionego bez potwierdzenia

#### Scenario: Kilka parków w jednym QSO
- **GIVEN** log ma jedno QSO na 40M emisją SSB z referencją POTA „SP-0001,SP-0002”
- **WHEN** operator otwiera szczegóły POTA
- **THEN** tabela ma wiersze SP-0001 i SP-0002, każdy z 1 QSO i „P” na 40M

#### Scenario: Referencje innego dyplomu
- **GIVEN** log ma QSO tylko z referencją WWFF SPFF-0001
- **WHEN** operator otwiera szczegóły POTA
- **THEN** tabela POTA nie ma żadnego wiersza, a SPFF-0001 jest w szczegółach WWFF

### Requirement: Podsumowanie listy referencji
Pod tabelą dyplomu referencyjnego SHALL być podsumowanie z wierszami CW, Data, Phone i Mix (wkd): liczba różnych referencji na paśmie w danej grupie i kolumna Razem dla wszystkich pasm. Podsumowanie MUST NOT zależeć od szukania.

#### Scenario: Podsumowanie Mix
- **GIVEN** SP/BZ-001 jest zrobiony na 20M w CW i fonii
- **WHEN** operator otwiera szczegóły SOTA
- **THEN** szczyt liczy się raz w wierszu Mix na 20M i po razie w wierszach CW i Phone na 20M

#### Scenario: Niezależność od szukania
- **GIVEN** szczegóły POTA pokazują podsumowanie
- **WHEN** operator wpisuje tekst szukania
- **THEN** liczby podsumowania się nie zmieniają

### Requirement: Aktualność dyplomów
Okno Dyplomy SHALL uwzględniać QSO zapisane, zmienione, usunięte, zaimportowane i potwierdzone w czasie pracy, bez ręcznego odświeżania.

#### Scenario: Zapis QSO z nowym krajem
- **GIVEN** otwarte szczegóły DXCC pokazują Japonię bez łączności
- **WHEN** operator zapisuje QSO z JA1ABC na 20M emisją CW
- **THEN** wiersz Japonii pokazuje „C” w kolorze zrobionego na 20M przy grupie CW i Mix, a podsumowanie CW wkd i Mix wkd na 20M rośnie o 1

### Requirement: Nagłówek potwierdzeń
Szczegóły każdego dyplomu SHALL mieć w nagłówku wiersz „Potwierdzenia:” z rodzajami potwierdzeń uznawanymi przez dyplom. Dla SOTA, POTA i WWFF wiersz MUST dodatkowo informować, że dyplom nie wymaga QSL.

#### Scenario: Nagłówek WAZ
- **WHEN** operator otwiera szczegóły WAZ
- **THEN** nagłówek pokazuje „Potwierdzenia: LoTW, karta, eQSL”

#### Scenario: Nagłówek POTA
- **WHEN** operator otwiera szczegóły POTA
- **THEN** nagłówek pokazuje „Potwierdzenia: LoTW, karta (dyplom nie wymaga QSL)”

### Requirement: Tabele dyplomów z listą zamkniętą
Szczegóły WAZ, WAC i WAS SHALL działać jak szczegóły DXCC: tabela pełnej puli podmiotów z macierzą pasm, przełącznik grupy emisji, ukrycie nierobionych, pole szukania, stałe podsumowanie wkd/cfd w grupach CW, Data, Phone i Mix z kolumną Razem oraz legenda. W nagłówku SHALL być liczba zrobionych i potwierdzonych podmiotów oraz liczba wszystkich podmiotów puli.

#### Scenario: Podsumowanie WAZ
- **GIVEN** jedyne QSO w logu to strefa 14 CW na 40M i strefa 14 CW na 20M, oba niepotwierdzone
- **WHEN** operator otwiera szczegóły WAZ
- **THEN** wiersz CW wkd ma 1 na 40M, 1 na 20M i 1 w kolumnie Razem

#### Scenario: Ukrycie nierobionych w WAC
- **GIVEN** log nie ma QSO z Oceanią
- **WHEN** operator zaznacza ukrycie nierobionych w szczegółach WAC
- **THEN** tabela nie ma wiersza Oceanii

### Requirement: Lista stref WAZ
Szczegóły WAZ SHALL pokazywać 40 stref CQ, od 1 do 40, z kolumną Strefa. Strefę QSO MUST wyznaczać pole strefy CQ zapisane w QSO. QSO bez strefy albo ze strefą spoza 1–40 MUST NOT być liczone w WAZ.

#### Scenario: Strefa bez łączności
- **GIVEN** log nie ma QSO ze strefą 2
- **WHEN** operator otwiera szczegóły WAZ
- **THEN** tabela ma wiersz strefy 2 z „.” we wszystkich kolumnach pasm

### Requirement: Lista kontynentów WAC
Szczegóły WAC SHALL pokazywać 6 kontynentów AF, AS, EU, NA, OC i SA z kolumnami Kod i Kontynent. Kontynent QSO MUST wyznaczać pole kontynentu zapisane w QSO. Antarktyda (AN) MUST NOT mieć wiersza ani być liczona.

#### Scenario: Antarktyda
- **GIVEN** log ma QSO tylko z kontynentem AN
- **WHEN** operator otwiera okno Dyplomy
- **THEN** WAC na liście pokazuje „0 / 6”, a tabela WAC nie ma wiersza AN

### Requirement: Lista stanów WAS
Szczegóły WAS SHALL pokazywać 50 stanów USA z kolumnami Kod i Stan. Stan MUST pochodzić z pola stanu w QSO z krajem DXCC 291 (USA), 6 (Alaska) albo 110 (Hawaje), bez względu na wielkość liter. Kod DC MUST liczyć się jako MD. Inne kody i QSO z innych krajów MUST NOT być liczone.

#### Scenario: Dystrykt Kolumbii
- **GIVEN** log ma QSO z W3ABC ze stanem „dc” i żadnego z Maryland
- **WHEN** operator otwiera szczegóły WAS
- **THEN** wiersz MD pokazuje łączność, a tabela nie ma wiersza DC

#### Scenario: Stan spoza USA
- **GIVEN** log ma QSO z VE3ABC (Kanada) z polem stanu „ON”
- **WHEN** operator otwiera szczegóły WAS
- **THEN** łączność nie liczy się w WAS

### Requirement: QSO z USA bez stanu
Nagłówek szczegółów WAS SHALL pokazywać liczbę QSO z USA, Alaską i Hawajami, których pole stanu jest puste albo nie wskazuje żadnego z 50 stanów ani DC.

#### Scenario: Brak stanu
- **GIVEN** log ma 3 QSO z USA: jedno ze stanem NY, jedno bez stanu i jedno ze stanem „XX”
- **WHEN** operator otwiera szczegóły WAS
- **THEN** nagłówek pokazuje „QSO z USA bez stanu: 2”

### Requirement: Nagłówek SOTA
Nagłówek szczegółów SOTA SHALL pokazywać liczbę szczytów, asocjacji (część referencji przed „/”) i regionów (część przed „-”).

#### Scenario: Liczniki nagłówka SOTA
- **GIVEN** log ma QSO ze szczytami SP/BZ-001, SP/BZ-003 i OK/KR-001
- **WHEN** operator otwiera szczegóły SOTA
- **THEN** nagłówek pokazuje 3 szczyty, 2 asocjacje i 2 regiony

### Requirement: Nagłówek POTA
Nagłówek szczegółów POTA SHALL pokazywać liczbę parków i programów (część referencji przed „-”).

#### Scenario: Liczniki nagłówka POTA
- **GIVEN** log ma QSO z parkami SP-0001, SP-0002 i K-0001
- **WHEN** operator otwiera szczegóły POTA
- **THEN** nagłówek pokazuje 3 parki i 2 programy

### Requirement: Nagłówek WWFF
Nagłówek szczegółów WWFF SHALL pokazywać liczbę obszarów i programów (część referencji przed „-”).

#### Scenario: Liczniki nagłówka WWFF
- **GIVEN** log ma QSO z obszarami SPFF-0001, SPFF-0123 i DLFF-0001
- **WHEN** operator otwiera szczegóły WWFF
- **THEN** nagłówek pokazuje 3 obszary i 2 programy

### Requirement: Nagłówek IOTA
Nagłówek szczegółów IOTA SHALL pokazywać liczbę wysp i kontynentów IOTA (część referencji przed „-”).

#### Scenario: Liczniki nagłówka IOTA
- **GIVEN** log ma QSO z wyspami EU-005, EU-024 i OC-001
- **WHEN** operator otwiera szczegóły IOTA
- **THEN** nagłówek pokazuje 3 wyspy i 2 kontynenty

### Requirement: Legenda oznaczeń
Pod podsumowaniem szczegółów każdego dyplomu poza VUCC SHALL być ta sama jednowierszowa legenda oznaczeń tabeli, ze znakami w tej samej czcionce i kolorach co w tabeli. Legenda MUST objaśniać litery C (CW), D (Data) i P (Phone), kolor potwierdzonego i zrobionego oraz „.” (brak). Legenda MUST NOT zależeć od filtrów i szukania. Legenda VUCC MUST objaśniać tylko kolor potwierdzonego i zrobionego lokatora, bez liter grup emisji.

#### Scenario: Legenda DXCC
- **WHEN** operator otwiera szczegóły DXCC
- **THEN** pod podsumowaniem widać opis liter C, D i P, przykład litery w kolorze potwierdzonego i zrobionego oraz „.” z opisem „brak”

#### Scenario: Ta sama legenda w dyplomie referencyjnym
- **WHEN** operator przechodzi ze szczegółów DXCC do szczegółów POTA
- **THEN** legenda pod podsumowaniem jest taka sama

#### Scenario: Legenda VUCC
- **WHEN** operator otwiera szczegóły VUCC
- **THEN** legenda pokazuje kolor potwierdzonego i zrobionego lokatora i nie ma liter C, D i P

### Requirement: Podsumowanie VUCC według kategorii
Szczegóły VUCC SHALL pokazywać osobno WKD, CFD, próg i następne wyróżnienie dla każdej kategorii: pasm od 6M do 1MM objętych dyplomem i Satellite. VUCC MUST NOT mieć wspólnego progu dla kilku kategorii. Szczegóły SHALL pokazywać listę lokatorów wybranej kategorii ze stanem potwierdzenia. Na liście dyplomów VUCC SHALL podawać liczbę różnych zrobionych lokatorów ze wszystkich kategorii, bez liczby wszystkich podmiotów.

#### Scenario: Progi i wyróżnienia VUCC
- **WHEN** operator otwiera szczegóły VUCC
- **THEN** progi wynoszą 100 dla 50 MHz, 144 MHz i Satellite, 50 dla 222 i 432 MHz, 25 dla 902 i 1296 MHz, 10 dla 2,3 GHz oraz 5 osobno dla 3,4, 5,7, 10, 24, 47, 75, 119, 142 i 241 GHz
- **AND** po progu kolejne poziomy są co 25 dla 50 MHz, 144 MHz i Satellite, co 10 dla 222 i 432 MHz oraz co 5 w pozostałych kategoriach

#### Scenario: Następne wyróżnienie
- **GIVEN** log ma 104 potwierdzone lokatory na 2M
- **WHEN** operator otwiera szczegóły VUCC
- **THEN** kategoria 144 MHz pokazuje CFD 104 i następne wyróżnienie 125

### Requirement: Lokatory zrobione i potwierdzone w VUCC
VUCC SHALL liczyć w każdej kategorii różne czteroznakowe lokatory Maidenhead korespondenta zapisane w QSO, bez względu na emisję. Gdy QSO ma lokatory graniczne, MUST liczyć się każdy z nich, a w przeciwnym razie lokator QSO. Lokator MUST być potwierdzony, gdy co najmniej jedno zaliczone QSO z tym lokatorem ma potwierdzenie LoTW albo kartę QSL, także gdy potwierdzenie podaje inny lokator albo go nie podaje. Lokator krótszy niż cztery znaki MUST NOT się liczyć.

#### Scenario: Lokator z granicy pól
- **GIVEN** QSO na 2M z lokatorami granicznymi JO90,JO91 i drugie QSO na 2M z lokatorem JO90ab, oba potwierdzone w LoTW
- **WHEN** operator sprawdza VUCC na 144 MHz
- **THEN** CFD obejmuje JO90 i JO91, po jednym razie

#### Scenario: Lokator poprawiony według karty
- **GIVEN** niepotwierdzone QSO na 2M z lokatorem JO90
- **WHEN** operator zmienia w Edycji QSO lokator na JO91, zaznacza otrzymaną kartę QSL i zapisuje
- **THEN** w VUCC na 144 MHz JO91 jest potwierdzony, a JO90 nie liczy się z tego QSO

#### Scenario: Inny lokator w LoTW
- **GIVEN** QSO na 2M z lokatorem JO91, a potwierdzenie LoTW podaje JO90
- **WHEN** operator sprawdza VUCC na 144 MHz
- **THEN** potwierdzony jest JO91, a JO90 nie liczy się z tego QSO

#### Scenario: Samo eQSL
- **GIVEN** jedyne QSO z lokatorem JO90 na 2M ma tylko potwierdzenie eQSL
- **WHEN** operator sprawdza VUCC na 144 MHz
- **THEN** JO90 jest zrobiony, ale niepotwierdzony

### Requirement: Mapa lokatorów VUCC
Szczegóły VUCC SHALL pokazywać, oprócz listy, mapę z zaznaczonymi zrobionymi lokatorami wybranej kategorii. Każdy lokator MUST być zaznaczony na swoim polu 2° × 1°, a zaznaczenie MUST odróżniać potwierdzone od tylko zrobionych. Mapa MUST działać bez internetu. Gdy kategoria nie ma zrobionych lokatorów, szczegóły MUST pokazywać komunikat zamiast mapy.

#### Scenario: Widok obejmuje zrobione lokatory
- **GIVEN** log ma na 2M potwierdzony lokator JO90 i niepotwierdzony JN48
- **WHEN** operator wybiera kategorię 144 MHz
- **THEN** mapa pokazuje oba pola w całości, JO90 w kolorze potwierdzonego, a JN48 w kolorze zrobionego

#### Scenario: Kategoria bez lokatorów
- **GIVEN** log bez QSO na 70CM
- **WHEN** operator wybiera kategorię 432 MHz
- **THEN** zamiast mapy widać komunikat o braku zrobionych lokatorów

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

### Requirement: Łączności kwalifikowane do VUCC
VUCC SHALL uwzględniać QSO od 1983-01-01 UTC. QSO z propagacją SAT MUST liczyć się tylko w Satellite, bez względu na pasma. Poza Satellite MUST NOT liczyć się QSO z innym pasmem odbioru niż nadawania ani QSO z propagacją RPT. QSO na SUBMM MUST NOT się liczyć.

#### Scenario: Łączność satelitarna na dwóch pasmach
- **GIVEN** potwierdzone QSO z propagacją SAT, pasmem 2M i pasmem odbioru 70CM
- **WHEN** operator otwiera szczegóły VUCC
- **THEN** lokator liczy się w Satellite, a nie na 144 i 432 MHz

#### Scenario: Data graniczna
- **GIVEN** dwa potwierdzone QSO na 6M z różnymi lokatorami, z 1982-12-31 i 1983-01-01 UTC
- **WHEN** operator otwiera szczegóły VUCC
- **THEN** liczy się tylko lokator z 1983-01-01

#### Scenario: Różne pasma bez satelity
- **GIVEN** QSO na 2M z pasmem odbioru 70CM i bez propagacji
- **WHEN** operator otwiera szczegóły VUCC
- **THEN** lokator tego QSO nie liczy się w żadnej kategorii

### Requirement: Wynik wstępny VUCC
Bez wybranego zakresu własnych QTH VUCC SHALL liczyć wszystkie QSO w logu, a wynik MUST być oznaczony jako wstępny.

#### Scenario: Log z dwóch QTH
- **GIVEN** log ma QSO na 6M z dwóch własnych lokatorów oddalonych o 250 km
- **WHEN** operator otwiera szczegóły VUCC
- **THEN** wynik na 50 MHz obejmuje lokatory z obu QTH i jest oznaczony jako wstępny

### Requirement: QSO do uzupełnienia w VUCC
Szczegóły VUCC SHALL pokazywać liczbę QSO w kategoriach VUCC z brakującymi danymi: bez czteroznakowego lokatora korespondenta albo bez własnego lokatora (`MY_GRIDSQUARE` ani `MY_VUCC_GRIDS`). Każde QSO MUST liczyć się raz. Brak własnego lokatora MUST NOT odbierać zaliczenia. QSO z pasm spoza VUCC bez propagacji SAT MUST NOT wchodzić do tej liczby.

#### Scenario: Braki w QSO
- **GIVEN** log ma QSO na 2M bez obu lokatorów, QSO na 2M z lokatorem JO90 bez własnego lokatora i QSO na 20M bez lokatorów
- **WHEN** operator otwiera szczegóły VUCC
- **THEN** liczba QSO do uzupełnienia wynosi 2, a JO90 jest zrobiony na 144 MHz

### Requirement: Nieudany odczyt danych VUCC
Gdy odczyt danych VUCC z logu się nie powiedzie, szczegóły VUCC SHALL pokazać komunikat zamiast liczb, a OxiLog MUST dodać wpis ERROR `VUCC: failed to read the log: <przyczyna>`.

#### Scenario: Błąd bazy
- **GIVEN** odczyt danych VUCC kończy się błędem bazy
- **WHEN** operator otwiera szczegóły VUCC
- **THEN** szczegóły pokazują komunikat o nieudanym odczycie, a Dziennik ma wpis ERROR z przyczyną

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

### Requirement: Wybór własnego znaku w Dyplomach
Okno Dyplomy SHALL mieć nad listą dyplomów listę rozwijaną „Mój znak” z pozycją „wszystkie” i alfabetycznie ułożonymi własnymi znakami, które występują w QSO otwartego logu. Domyślnie MUST być wybrana pozycja „wszystkie”. Znaki różniące się dodatkiem, np. SP8ABC i SP8ABC/P, MUST być osobnymi pozycjami.

#### Scenario: Znaki z logu
- **GIVEN** log z QSO pod znakami SP8ABC i SP8ABC/P oraz z profilem ze znakiem SP8XYZ bez QSO
- **WHEN** operator otwiera okno Dyplomy i rozwija listę „Mój znak”
- **THEN** lista ma kolejno pozycje „wszystkie”, SP8ABC i SP8ABC/P

### Requirement: Dyplomy liczone dla własnego znaku
Po wyborze znaku wszystkie dyplomy SHALL liczyć się tylko z QSO zrobionych pod tym znakiem: liczniki na liście dyplomów, tabele, nagłówki, podsumowania i lokatory VUCC. Potwierdzenia QSO pod innymi znakami MUST NOT się liczyć. Wybór „wszystkie” MUST obejmować wszystkie QSO logu, także bez znaku stacji. Wybór MUST NOT zmieniać okna DXCC, oznaczeń spotów ani okna Log.

#### Scenario: Wybór znaku
- **GIVEN** log z QSO z Monako na 20M pod SP8ABC i z Japonią na 20M pod SP8XYZ
- **WHEN** operator wybiera SP8ABC
- **THEN** w DXCC zrobione jest Monako, a Japonia nie, i licznik DXCC na liście dyplomów wynosi 1

#### Scenario: Potwierdzenie pod innym znakiem
- **GIVEN** niepotwierdzone QSO z Monako pod SP8ABC i potwierdzone w LoTW QSO z Monako pod SP8XYZ
- **WHEN** operator wybiera SP8ABC
- **THEN** Monako jest zrobione, ale niepotwierdzone

#### Scenario: Zmiana dyplomu
- **GIVEN** wybrany znak SP8ABC w szczegółach DXCC
- **WHEN** operator przechodzi do SOTA, a potem do VUCC
- **THEN** oba dyplomy obejmują tylko QSO pod SP8ABC, a wybór znaku się nie zmienia

#### Scenario: Pozostałe okna
- **GIVEN** Japonia zrobiona tylko pod SP8XYZ
- **WHEN** operator wybiera w Dyplomach SP8ABC
- **THEN** okno DXCC i oznaczenia spotów nadal pokazują Japonię jako zrobioną

### Requirement: Własny znak QSO w dyplomach
Własnym znakiem QSO SHALL być znak stacji z Profilu QSO, a w QSO bez profilu znak stacji zapisany w QSO. Gdy QSO z profilem ma nadpisany znak stacji, MUST liczyć się znak nadpisany.

#### Scenario: QSO z profilem
- **GIVEN** QSO w profilu „Dom” ze znakiem SP8ABC, bez nadpisań
- **WHEN** operator wybiera SP8ABC
- **THEN** QSO liczy się w dyplomach

#### Scenario: QSO bez profilu
- **GIVEN** QSO bez profilu ze znakiem stacji SP8ABC
- **WHEN** operator wybiera SP8ABC
- **THEN** QSO liczy się w dyplomach

#### Scenario: Nadpisany znak
- **GIVEN** QSO z importu w profilu ze znakiem SP8ABC, z nadpisanym znakiem stacji SP8XYZ
- **WHEN** operator wybiera SP8ABC, a potem SP8XYZ
- **THEN** QSO liczy się tylko przy SP8XYZ

### Requirement: Aktualność wyboru własnego znaku
Lista znaków i wyniki dla wybranego znaku SHALL odświeżać się po zmianie QSO i Profili QSO bez ponownego otwierania okna. Gdy w logu nie ma już QSO pod wybranym znakiem, wybór MUST wrócić do „wszystkie”. Wybór MUST zostać po zamknięciu i otwarciu okna Dyplomy, a po otwarciu innego logu wrócić do „wszystkie”.

#### Scenario: Nowe QSO
- **GIVEN** wybrany znak SP8ABC
- **WHEN** operator zapisuje QSO z nowym krajem w profilu ze znakiem SP8XYZ
- **THEN** wyniki dla SP8ABC się nie zmieniają, a lista znaków zawiera SP8XYZ

#### Scenario: Zmiana znaku w profilu
- **GIVEN** wybrany znak SP8ABC, który ma tylko profil „Dom” z 30 QSO bez nadpisań
- **WHEN** operator zmienia znak profilu „Dom” na SP8XYZ
- **THEN** wybór wraca do „wszystkie”, a lista zawiera SP8XYZ zamiast SP8ABC

#### Scenario: Inny log
- **GIVEN** wybrany znak SP8ABC
- **WHEN** operator otwiera inny log, w którym też są QSO pod SP8ABC
- **THEN** wybrana jest pozycja „wszystkie”

### Requirement: DXCC 0 w dyplomie DXCC
QSO z DXCC 0 SHALL NOT liczyć się w dyplomie DXCC: w liczniku na liście dyplomów, nagłówku, tabeli i podsumowaniu ani jako powód dodania kolumny pasma. W pozostałych dyplomach MUST liczyć się według ich własnych pól, np. strefy CQ albo referencji.

#### Scenario: Jedyne QSO z DXCC 0
- **GIVEN** log ma tylko jedno QSO, na 2M, z DXCC 0 i strefą CQ 14
- **WHEN** operator otwiera szczegóły DXCC, a potem WAZ
- **THEN** w DXCC licznik zrobionych krajów i podsumowanie mają 0 i nie ma kolumny 2M, a w WAZ zrobiona jest strefa 14
