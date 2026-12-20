# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Lista szczytów SOTA`
- TO: `### Requirement: Lista referencji`

- FROM: `### Requirement: Nagłówek i podsumowanie SOTA`
- TO: `### Requirement: Podsumowanie listy referencji`

## MODIFIED Requirements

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

### Requirement: Aktualność dyplomów
Okno Dyplomy SHALL uwzględniać QSO zapisane, zmienione, usunięte, zaimportowane i potwierdzone w czasie pracy, bez ręcznego odświeżania.

#### Scenario: Zapis QSO z nowym krajem
- **GIVEN** otwarte szczegóły DXCC pokazują Japonię bez łączności
- **WHEN** operator zapisuje QSO z JA1ABC na 20M emisją CW
- **THEN** wiersz Japonii pokazuje „C” w kolorze zrobionego na 20M przy grupie CW i Mix, a podsumowanie CW wkd i Mix wkd na 20M rośnie o 1

### Requirement: Okno Dyplomy
Program SHALL udostępniać okno „Dyplomy”, dostępne przy otwartym logu. Okno MUST być zawsze osobnym oknem systemowym, także w trybie jednookienkowym. Po lewej stronie okno SHALL pokazywać listę dyplomów (DXCC, SOTA, POTA, WWFF, IOTA) z liczbą zrobionych podmiotów, a dla dyplomów o znanej liczbie podmiotów w postaci „zrobione / wszystkie”. Po prawej SHALL pokazywać szczegóły dyplomu wybranego na liście.

#### Scenario: Okno w trybie jednookienkowym
- **GIVEN** program działa w trybie jednookienkowym z otwartym logiem
- **WHEN** operator wybiera Dyplomy → Dyplomy
- **THEN** okno Dyplomy otwiera się jako osobne okno systemowe, a nie jako ramka okna głównego

#### Scenario: Wybór dyplomu
- **GIVEN** otwarte okno Dyplomy pokazuje szczegóły DXCC
- **WHEN** operator wybiera na liście SOTA
- **THEN** prawa strona okna pokazuje szczegóły SOTA

#### Scenario: Liczniki na liście
- **GIVEN** log ma QSO z 287 krajami DXCC z listy 340 krajów i z 412 szczytami SOTA
- **WHEN** operator otwiera okno Dyplomy
- **THEN** wiersz DXCC na liście pokazuje „287 / 340”, a wiersz SOTA „412”

#### Scenario: Kolejność dyplomów
- **WHEN** operator otwiera okno Dyplomy
- **THEN** lista po lewej ma kolejno DXCC, SOTA, POTA, WWFF i IOTA

### Requirement: Kolumny pasm dyplomu
Tabele dyplomu SHALL mieć kolumnę dla każdego pasma ze stałego zestawu dyplomu: DXCC i IOTA od 160M do 6M, SOTA, POTA i WWFF od 160M do 70CM. Gdy w logu są łączności liczone w dyplomie na pasmach spoza zestawu, tabele MUST mieć także ich kolumny. Kolumny MUST być ułożone w kolejności pasm od najdłuższej fali.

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

## ADDED Requirements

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
