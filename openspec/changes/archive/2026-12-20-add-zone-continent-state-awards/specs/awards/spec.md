# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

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
