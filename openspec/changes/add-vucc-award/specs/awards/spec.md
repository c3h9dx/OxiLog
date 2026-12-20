# Spec Delta

## MODIFIED Requirements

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

### Requirement: Kolumny pasm dyplomu
Tabele pasm dyplomów DXCC, WAZ, WAC, WAS, SOTA, POTA, WWFF i IOTA SHALL mieć kolumnę dla każdego pasma ze stałego zestawu dyplomu: DXCC, WAZ, WAC, WAS i IOTA od 160M do 6M, SOTA, POTA i WWFF od 160M do 70CM. Gdy w logu są łączności liczone w dyplomie na pasmach spoza zestawu, tabele MUST mieć także ich kolumny. Kolumny MUST być ułożone w kolejności pasm od najdłuższej fali.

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
Podmiot SHALL liczyć się w dyplomie jako potwierdzony, gdy co najmniej jedno pasujące QSO ma potwierdzenie uznawane przez ten dyplom. WAZ MUST uznawać LoTW, kartę QSL i eQSL. Pozostałe dyplomy (DXCC, WAC, WAS, VUCC, SOTA, POTA, WWFF, IOTA) MUST uznawać tylko LoTW i kartę QSL. VUCC MUST stosować ponadto wymagania dotyczące potwierdzonych lokatorów. Ustawienie eQSL okna DXCC MUST NOT wpływać na dyplomy.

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

### Requirement: Podsumowanie VUCC według kategorii
VUCC SHALL pokazywać osobno WKD, CFD, próg i następne wyróżnienie dla każdego obsługiwanego pasma oraz Satellite. Wspólny próg dla kilku pasm jest niedozwolony. Na liście dyplomów VUCC SHALL podawać liczbę różnych zrobionych lokatorów z wybranego zakresu, bez wspólnego mianownika. Szczegóły SHALL udostępniać listę lokatorów dla wybranej kategorii oraz liczbę QSO wymagających uzupełnienia danych.

#### Scenario: Progi i wyróżnienia VUCC
- **WHEN** operator otwiera szczegóły VUCC
- **THEN** progi wynoszą 100 dla 50 MHz, 144 MHz i Satellite, 50 dla 222 i 432 MHz, 25 dla 902 i 1296 MHz, 10 dla 2,3 GHz oraz 5 osobno dla 3,4, 5,7, 10, 24, 47, 75, 119, 142 i 241 GHz oraz kategorii Laser od 300 GHz
- **AND** po progu podstawowym kolejne poziomy są odpowiednio co 25 dla 50 MHz, 144 MHz i Satellite, co 10 dla 222 i 432 MHz oraz co 5 w pozostałych kategoriach

### Requirement: Lokatory zrobione i potwierdzone w VUCC
VUCC SHALL liczyć unikalne czteroznakowe lokatory Maidenhead w każdej kategorii niezależnie od emisji. WKD MUST uwzględniać poprawne lokatory z QSO i jego kwalifikujących się potwierdzeń. CFD MUST wymagać lokatora z LoTW lub ze sprawdzonej karty dla tego samego kwalifikującego się QSO. Poprawna lista dwóch lub czterech sąsiednich pól spełniająca warunek pracy na granicy SHALL uwzględniać każdy potwierdzony lokator raz.

#### Scenario: Lokator z granicy pól
- **GIVEN** potwierdzenie LoTW na 2 m z listą `JO90,JO91` i drugie potwierdzenie na 2 m z `JO90ab`
- **WHEN** operator sprawdza VUCC na 2 m
- **THEN** licznik CFD obejmuje JO90 i JO91, po jednym razie

#### Scenario: LoTW bez lokatora
- **GIVEN** QSO na 2 m z zapisanym JO90 ma potwierdzenie LoTW bez lokatora i nie ma weryfikowanej karty
- **WHEN** operator sprawdza VUCC na 2 m
- **THEN** widzi JO90 w WKD, bez kredytu CFD i z informacją o brakujących danych potwierdzenia

### Requirement: Łączności kwalifikowane do VUCC
VUCC SHALL uwzględniać QSO od 1983-01-01. SAT MUST trafiać do Satellite bez względu na pasma nadawania i odbioru. Łączności cross-band i przez aktywne przemienniki MUST być pomijane poza Satellite. Łączności ze stacjami w powietrzu MUST być pomijane, a łączności ze stacjami na statkach MAY się kwalifikować.

#### Scenario: Łączność satelitarna na dwóch pasmach
- **GIVEN** kwalifikujące się QSO przez satelitę 2 m / 70 cm z potwierdzonym lokatorem
- **WHEN** operator otwiera podsumowanie VUCC
- **THEN** lokator liczy się w Satellite, bez kredytu dla 2 m i 70 cm

#### Scenario: Data graniczna
- **GIVEN** dwa kwalifikujące się poza datą QSO na 6 m z różnymi potwierdzonymi lokatorami, z 1982-12-31 i 1983-01-01 UTC
- **WHEN** operator otwiera podsumowanie VUCC
- **THEN** liczy się tylko lokator z 1983-01-01

### Requirement: Wynik wstępny VUCC
Dopóki operator nie zweryfikuje zakresu własnych QTH, VUCC SHALL liczyć wszystkie QSO w logu i MUST oznaczać wynik jako wstępny. Szczegóły VUCC SHALL pokazywać liczbę QSO bez własnego lokatora jako QSO wymagające uzupełnienia danych.

#### Scenario: Log z dwóch QTH
- **GIVEN** log ma QSO na 6 m z dwóch własnych lokatorów oddalonych o 250 km
- **WHEN** operator otwiera szczegóły VUCC
- **THEN** wynik na 6 m obejmuje lokatory z obu QTH i jest oznaczony jako wstępny

#### Scenario: QSO bez własnego lokatora
- **GIVEN** QSO na 2 m, którego profil i nadpisania nie mają własnego lokatora
- **WHEN** operator otwiera szczegóły VUCC
- **THEN** QSO liczy się w liczbie QSO wymagających uzupełnienia danych
