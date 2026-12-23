# Spec Delta

## ADDED Requirements

### Requirement: Lista emisji w układzie Contest
W układzie Contest emisję SHALL wybierać się z listy zawierającej emisje z definicji zawodów w kolejności z definicji. Gdy definicja nie podaje emisji, lista MUST zawierać emisje zaznaczone na karcie Emisje w Ustawieniach. Pole MUST pokazywać bieżącą emisję także wtedy, gdy nie ma jej na liście, np. wstęgę ustawioną przez radio.

#### Scenario: Emisje zawodów
- **GIVEN** aktywne zawody SP DX z emisjami CW i SSB, na karcie Emisje zaznaczone także FT8 i RTTY
- **WHEN** operator rozwija listę emisji w New QSO
- **THEN** lista ma tylko pozycje CW i SSB

#### Scenario: Zawody bez podanych emisji
- **GIVEN** aktywne zawody, których definicja nie podaje emisji, a na karcie Emisje zaznaczone tylko CW, SSB i FT8
- **WHEN** operator rozwija listę emisji w New QSO
- **THEN** lista ma pozycje CW, SSB i FT8

#### Scenario: Wstęga z radia
- **GIVEN** aktywne zawody SP DX i emisja CW w New QSO
- **WHEN** operator przełącza połączone radio na USB
- **THEN** pole emisji pokazuje USB, a lista nadal ma tylko CW i SSB

### Requirement: Emisja z New QSO w filtrze Band Mapy
Wybór emisji z listy w układzie Contest SHALL ustawiać tę emisję w filtrze emisji Band Mapy, także przy zamkniętym oknie Band Map i przy ponownym wyborze tej samej emisji. Zmiana emisji przez radio, spot albo wejście w zawody MUST NOT zmieniać filtra.

#### Scenario: Wybór emisji
- **GIVEN** aktywne zawody SP DX, filtr Band Mapy „Wszystkie emisje”, na skali spoty w CW i SSB
- **WHEN** operator wybiera w New QSO emisję CW
- **THEN** filtr Band Mapy pokazuje CW, a spoty w SSB znikają ze skali

#### Scenario: Zmiana emisji w radiu
- **GIVEN** aktywne zawody SP DX i filtr Band Mapy ustawiony na CW
- **WHEN** operator przełącza połączone radio na USB
- **THEN** New QSO ma emisję USB, a filtr Band Mapy nadal pokazuje CW

#### Scenario: Kliknięcie spotu
- **GIVEN** aktywne zawody SP DX i filtr „Wszystkie emisje”
- **WHEN** operator klika na Band Mapie spot w SSB
- **THEN** New QSO ma emisję SSB, a filtr nadal pokazuje „Wszystkie emisje”

### Requirement: RST po zmianie emisji w układzie Contest
Gdy w układzie Contest emisja zmieni się między fonią a CW lub emisją cyfrową, pole RST z domyślną wartością poprzedniej emisji SHALL dostać domyślną wartość nowej: 59 dla fonii, 599 dla pozostałych. Dotyczy to zmiany z listy i z radia. Inna wartość wpisana przez operatora MUST pozostać bez zmian, a pusty RST MUST pozostać pusty.

#### Scenario: Przejście z CW na SSB
- **GIVEN** aktywne zawody SP DX, emisja CW, oba RST 599, wpisany znak i grupa odebrana
- **WHEN** operator wybiera z listy SSB
- **THEN** oba RST pokazują 59, a znak i grupa odebrana się nie zmieniają

#### Scenario: Raport wpisany ręcznie
- **GIVEN** aktywne zawody SP DX, emisja CW, RST nadany 599, RST odebrany zmieniony na 579
- **WHEN** operator wybiera z listy SSB
- **THEN** RST nadany pokazuje 59, a RST odebrany nadal 579

#### Scenario: Zmiana emisji w radiu
- **GIVEN** aktywne zawody SP DX, emisja USB, oba RST 59
- **WHEN** operator przełącza połączone radio na CW
- **THEN** oba RST pokazują 599

#### Scenario: Zmiana wstęgi
- **GIVEN** aktywne zawody SP DX, emisja USB i oba RST 59
- **WHEN** emisja zmienia się na LSB
- **THEN** oba RST nadal pokazują 59

### Requirement: Pasmo w układzie Contest
W układzie Contest pasmo QSO, sprawdzenie duplikatu i mnożniki SHALL wynikać wyłącznie z częstotliwości w New QSO. Częstotliwość pusta albo poza pasmami MUST oznaczać brak pasma, a nie poprzednie pasmo. Próba zapisu bez częstotliwości MUST NOT zapisać QSO i MUST wskazać brak częstotliwości na pasku stanu i we wpisie ERROR w Dzienniku.

#### Scenario: Pasmo zapisanego QSO
- **GIVEN** aktywne zawody SP DX, wcześniejsze QSO na 20M
- **WHEN** operator wpisuje częstotliwość 7012,5 kHz i zapisuje poprawne QSO
- **THEN** QSO ma pasmo 40M

#### Scenario: Skasowana częstotliwość
- **GIVEN** aktywne zawody SP DX, poprzednie QSO na 20M, wpisany znak i poprawna wymiana
- **WHEN** operator kasuje częstotliwość i próbuje zapisać QSO
- **THEN** program nie zapisuje QSO, zachowuje wpis i podaje, że częstotliwość jest wymagana

#### Scenario: Pasmo wpisane w układzie Standard
- **GIVEN** w układzie Standard wpisane pasmo 40M i pusta częstotliwość
- **WHEN** operator przechodzi do trybu Contest, wpisuje znak z wymianą i próbuje zapisać QSO
- **THEN** program nie zapisuje QSO na 40M i podaje, że częstotliwość jest wymagana

## MODIFIED Requirements

### Requirement: Układ Contest
New QSO w Contest SHALL pokazywać w drugim wierszu znak, RST nadany, grupę nadawaną, RST odebrany i grupę odebraną, w tej kolejności, z uwzględnieniem pól przewidzianych w zawodach. Trzeci wiersz MUST zawierać częstotliwość i emisję, czwarty przyciski radiowe Run i S&P oraz Zapisz, a piąty przyciski F1–F8 aktywnego trybu. Układ MUST NOT mieć pola pasma. Domyślne RST MUST wynosić 599 dla CW i emisji cyfrowych oraz 59 dla fonii i wracać do tych wartości po zapisie.

#### Scenario: Raporty po zapisie
- **GIVEN** układ Contest, emisja CW, RST odebrany zmieniony na 579
- **WHEN** użytkownik zapisuje QSO
- **THEN** pola RST pokazują 599 i 599, a kursor jest w polu znaku

#### Scenario: Wiersze formularza
- **WHEN** operator otwiera New QSO w trybie Contest
- **THEN** pod wierszem z częstotliwością i emisją jest wiersz z Run, S&P i Zapisz, a pod nim przyciski F1–F8, a formularz nie ma pola pasma

### Requirement: Pasmo z częstotliwości
Gdy użytkownik wpisze w New QSO w układzie Standard częstotliwość leżącą w jednym z pasm krótkofalarskich, program SHALL ustawić pole pasma na to pasmo. Częstotliwość poza pasmami MUST zostawić pole pasma bez zmian.

#### Scenario: Wpis częstotliwości
- **GIVEN** puste pole pasma
- **WHEN** użytkownik wpisuje częstotliwość 7012,5 kHz
- **THEN** pole pasma pokazuje 40M

#### Scenario: Częstotliwość innego pasma niż wpisane
- **GIVEN** pole pasma 20M
- **WHEN** użytkownik wpisuje częstotliwość 3525 kHz
- **THEN** pole pasma pokazuje 80M
