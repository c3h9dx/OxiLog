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

## ADDED Requirements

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
Domyślny widok mapy lokatorów VUCC MUST obejmować wszystkie zrobione lokatory kategorii. Operator SHALL móc przybliżać i oddalać mapę kółkiem myszy, przesuwać ją przeciąganiem i dwuklikiem wrócić do domyślnego widoku. Przy największym powiększeniu mapa MUST mieścić siatkę 3 × 3 pól dwuznakowych (60° × 30°). Mapa SHALL podpisywać pola dwuznakowe i podawać nazwę lokatora pod kursorem.

#### Scenario: Przybliżenie
- **WHEN** operator obraca kółko myszy do przodu nad mapą
- **THEN** mapa się przybliża, a miejsce pod kursorem zostaje pod kursorem

#### Scenario: Największe powiększenie
- **WHEN** operator przybliża mapę kółkiem do oporu
- **THEN** mapa pokazuje obszar 3 × 3 podpisanych pól dwuznakowych i dalej się nie przybliża

#### Scenario: Powrót do całości
- **GIVEN** przybliżona i przesunięta mapa
- **WHEN** operator klika ją dwukrotnie
- **THEN** mapa znów obejmuje wszystkie zrobione lokatory kategorii

#### Scenario: Zmiana kategorii
- **GIVEN** mapa kategorii 144 MHz przybliżona przez operatora
- **WHEN** operator wybiera kategorię 432 MHz
- **THEN** mapa obejmuje wszystkie zrobione lokatory na 432 MHz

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
