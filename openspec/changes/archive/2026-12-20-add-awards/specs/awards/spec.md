# Spec Delta

## Purpose

Okno Dyplomy podsumowuje postęp w programach dyplomowych (DXCC, SOTA) na podstawie QSO zapisanych w logu: które podmioty są zrobione i potwierdzone, na jakich pasmach i w jakich grupach emisji.

## ADDED Requirements

### Requirement: Okno Dyplomy
Program SHALL udostępniać okno „Dyplomy”, dostępne przy otwartym logu. Okno MUST być zawsze osobnym oknem systemowym, także w trybie jednookienkowym. Po lewej stronie okno SHALL pokazywać listę dyplomów (DXCC, SOTA) z liczbą zrobionych podmiotów, a dla dyplomów o znanej liczbie podmiotów w postaci „zrobione / wszystkie”. Po prawej SHALL pokazywać szczegóły dyplomu wybranego na liście.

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

### Requirement: Menu Dyplomy
Program SHALL mieć menu „Dyplomy” położone między menu Operator a Okno, z pozycją „Dyplomy” aktywną przy otwartym logu. Pozycja MUST otwierać okno Dyplomy albo przenosić je na wierzch, nigdy go nie zamykać, i MUST NOT mieć znacznika otwarcia.

#### Scenario: Ponowny wybór z menu
- **GIVEN** okno Dyplomy jest otwarte
- **WHEN** operator ponownie wybiera Dyplomy → Dyplomy
- **THEN** okno pozostaje otwarte i przechodzi na wierzch

#### Scenario: Bez logu
- **GIVEN** żaden log nie jest otwarty
- **WHEN** operator rozwija menu Dyplomy
- **THEN** pozycja Dyplomy jest nieaktywna

### Requirement: Potwierdzenie w dyplomach
Podmiot SHALL liczyć się w dyplomie jako potwierdzony, gdy co najmniej jedno pasujące QSO ma potwierdzenie LoTW albo kartą QSL. Potwierdzenie eQSL MUST NOT liczyć się w dyplomach, niezależnie od ustawienia eQSL okna DXCC.

#### Scenario: Tylko eQSL
- **GIVEN** jedyne QSO z Monako ma potwierdzenie eQSL, a w oknie DXCC włączone jest liczenie eQSL
- **WHEN** operator otwiera szczegóły DXCC w oknie Dyplomy
- **THEN** Monako jest zrobione, ale niepotwierdzone

#### Scenario: Karta QSL
- **GIVEN** QSO z Monako na 40M ma potwierdzenie kartą QSL
- **WHEN** operator otwiera szczegóły DXCC
- **THEN** Monako na 40M jest potwierdzone

### Requirement: Kolumny pasm dyplomu
Tabele dyplomu SHALL mieć kolumnę dla każdego pasma ze stałego zestawu dyplomu: DXCC od 160M do 6M, SOTA od 160M do 70CM. Gdy w logu są łączności liczone w dyplomie na pasmach spoza zestawu, tabele MUST mieć także ich kolumny. Kolumny MUST być ułożone w kolejności pasm od najdłuższej fali.

#### Scenario: Pasmo spoza zestawu
- **GIVEN** log ma QSO z krajem DXCC na 2M
- **WHEN** operator otwiera szczegóły DXCC
- **THEN** tabela ma kolumny od 160M do 6M i kolumnę 2M po 6M

#### Scenario: Puste pasmo z zestawu
- **GIVEN** log nie ma żadnego QSO na 60M
- **WHEN** operator otwiera szczegóły DXCC
- **THEN** tabela ma kolumnę 60M z pustymi komórkami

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
Komórka pasma w wierszu kraju SHALL pokazywać „P”, gdy kraj jest potwierdzony na tym paśmie, „Z”, gdy jest zrobiony bez potwierdzenia, a w przeciwnym razie „.”. Przełącznik grupy emisji Mix / CW / Fonia / Cyfr. SHALL ograniczać komórki do QSO z wybranej grupy; Mix uwzględnia wszystkie QSO.

#### Scenario: Grupa emisji
- **GIVEN** Monako jest zrobione na 20M tylko emisją FT8
- **WHEN** operator wybiera grupę CW
- **THEN** komórka Monako na 20M pokazuje „.”, a po wybraniu Cyfr. albo Mix pokazuje „Z”

### Requirement: Filtry listy DXCC
Szczegóły DXCC SHALL mieć opcję ukrycia nierobionych krajów i pole szukania. Ukrycie MUST pokazywać tylko kraje mające co najmniej jedną komórkę inną niż „.” przy bieżącej grupie emisji. Szukanie MUST pokazywać tylko kraje, których prefiks albo nazwa zawiera wpisany tekst, bez względu na wielkość liter.

#### Scenario: Ukrycie nierobionych
- **GIVEN** log nie ma QSO z Bouvet
- **WHEN** operator zaznacza ukrycie nierobionych krajów
- **THEN** tabela nie ma wiersza Bouvet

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

### Requirement: Lista szczytów SOTA
Szczegóły SOTA SHALL pokazywać tylko szczyty, z którymi jest co najmniej jedno QSO, posortowane po referencji, z kolumnami Referencja, QSO (liczba łączności), Pierwsza (data pierwszego QSO) i kolumnami pasm. Komórka pasma MUST zawierać litery grup emisji łączności na tym paśmie: C (CW), D (Data), F (Fonia), w kolorach stanu jak symbole macierzy DXCC; „.” oznacza brak QSO. Pole szukania MUST filtrować po referencji.

#### Scenario: Szczyt w dwóch emisjach
- **GIVEN** log ma QSO z SP/BZ-001 na 20M emisją CW, na 20M emisją SSB i na 40M emisją CW, z których najwcześniejsze było 2025-06-14
- **WHEN** operator otwiera szczegóły SOTA
- **THEN** wiersz SP/BZ-001 ma 3 QSO, datę 2025-06-14, „CF” na 20M i „C” na 40M

#### Scenario: Wielkość liter referencji
- **GIVEN** log ma QSO z referencjami „sp/bz-001” i „SP/BZ-001”
- **WHEN** operator otwiera szczegóły SOTA
- **THEN** tabela ma jeden wiersz SP/BZ-001 z oboma QSO

#### Scenario: Kolor litery
- **GIVEN** QSO z SP/BZ-001 na 20M w CW ma potwierdzenie kartą QSL, a QSO w SSB tylko eQSL
- **WHEN** operator otwiera szczegóły SOTA
- **THEN** litera „C” na 20M ma kolor potwierdzonego, a „F” kolor zrobionego bez potwierdzenia

### Requirement: Nagłówek i podsumowanie SOTA
Nagłówek szczegółów SOTA SHALL pokazywać liczbę szczytów, asocjacji (część referencji przed „/”) i regionów (część przed „-”). Pod tabelą SHALL być podsumowanie z wierszami CW, Data, Phone i Mix (wkd): liczba różnych szczytów na paśmie w danej grupie i kolumna Razem dla wszystkich pasm. Podsumowanie MUST NOT zależeć od szukania.

#### Scenario: Liczniki nagłówka
- **GIVEN** log ma QSO ze szczytami SP/BZ-001, SP/BZ-003 i OK/KR-001
- **WHEN** operator otwiera szczegóły SOTA
- **THEN** nagłówek pokazuje 3 szczyty, 2 asocjacje i 2 regiony

#### Scenario: Podsumowanie Mix
- **GIVEN** SP/BZ-001 jest zrobiony na 20M w CW i fonii
- **WHEN** operator otwiera szczegóły SOTA
- **THEN** szczyt liczy się raz w wierszu Mix na 20M i po razie w wierszach CW i Phone na 20M

### Requirement: Aktualność dyplomów
Okno Dyplomy SHALL uwzględniać QSO zapisane, zmienione, usunięte, zaimportowane i potwierdzone w czasie pracy, bez ręcznego odświeżania.

#### Scenario: Zapis QSO z nowym krajem
- **GIVEN** otwarte szczegóły DXCC pokazują Japonię bez łączności
- **WHEN** operator zapisuje QSO z JA1ABC na 20M emisją CW
- **THEN** wiersz Japonii pokazuje „Z” na 20M przy grupie CW i Mix, a podsumowanie CW wkd i Mix wkd na 20M rośnie o 1
