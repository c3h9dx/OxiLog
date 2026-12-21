# awards Specification

## Purpose

Okno Dyplomy podsumowuje postęp w programach dyplomowych (DXCC, SOTA) na podstawie QSO zapisanych w logu: które podmioty są zrobione i potwierdzone, na jakich pasmach i w jakich grupach emisji.

## Requirements

### Requirement: Okno Dyplomy
Program SHALL udostępniać okno „Dyplomy”, dostępne przy otwartym logu. Okno MUST być zawsze osobnym oknem systemowym, także w trybie jednookienkowym. Po lewej stronie okno SHALL pokazywać listę dyplomów (DXCC, WAZ, WAC, WAS, SOTA, POTA, WWFF, IOTA) z liczbą zrobionych podmiotów, a dla dyplomów o znanej liczbie podmiotów w postaci „zrobione / wszystkie”. Po prawej SHALL pokazywać szczegóły dyplomu wybranego na liście.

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
- **THEN** lista po lewej ma kolejno DXCC, WAZ, WAC, WAS, SOTA, POTA, WWFF i IOTA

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
Podmiot SHALL liczyć się w dyplomie jako potwierdzony, gdy co najmniej jedno pasujące QSO ma potwierdzenie uznawane przez ten dyplom. WAZ MUST uznawać LoTW, kartę QSL i eQSL. Pozostałe dyplomy (DXCC, WAC, WAS, SOTA, POTA, WWFF, IOTA) MUST uznawać tylko LoTW i kartę QSL. Ustawienie eQSL okna DXCC MUST NOT wpływać na dyplomy.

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
Tabele dyplomu SHALL mieć kolumnę dla każdego pasma ze stałego zestawu dyplomu: DXCC, WAZ, WAC, WAS i IOTA od 160M do 6M, SOTA, POTA i WWFF od 160M do 70CM. Gdy w logu są łączności liczone w dyplomie na pasmach spoza zestawu, tabele MUST mieć także ich kolumny. Kolumny MUST być ułożone w kolejności pasm od najdłuższej fali.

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
Pod podsumowaniem szczegółów każdego dyplomu SHALL być ta sama jednowierszowa legenda oznaczeń tabeli, ze znakami w tej samej czcionce i kolorach co w tabeli. Legenda MUST objaśniać litery C (CW), D (Data) i P (Phone), kolor potwierdzonego i zrobionego oraz „.” (brak). Legenda MUST NOT zależeć od filtrów i szukania.

#### Scenario: Legenda DXCC
- **WHEN** operator otwiera szczegóły DXCC
- **THEN** pod podsumowaniem widać opis liter C, D i P, przykład litery w kolorze potwierdzonego i zrobionego oraz „.” z opisem „brak”

#### Scenario: Ta sama legenda w dyplomie referencyjnym
- **WHEN** operator przechodzi ze szczegółów DXCC do szczegółów POTA
- **THEN** legenda pod podsumowaniem jest taka sama
