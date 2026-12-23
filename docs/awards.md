# Jak OxiLog liczy dyplomy

Ten dokument opisuje, jak okno **Dyplomy** liczy postęp. To statystyka z QSO zapisanych w logu, a nie wynik wydawcy dyplomu. Regulaminy samych dyplomów opisuje [dyplomy_krotkofalarskie.md](dyplomy_krotkofalarskie.md). Ostatnia sekcja wymienia różnice między nimi.

## Wspólne zasady

- **Źródło danych:** wszystkie QSO w logu, bez filtra profilu, albo tylko QSO pod wybranym własnym znakiem. Stan odświeża się po zapisie, edycji, imporcie ADIF i imporcie potwierdzeń.
- **VUCC** ma własne zasady: nie dzieli się na emisje i nie ma kolumn pasm. Opisuje je sekcja [VUCC](#vucc), a punkty niżej dotyczą pozostałych dyplomów.
- **Grupy emisji:** każde QSO należy do Mix oraz do grupy swojej emisji: CW, Data (emisje cyfrowe) albo Phone. Emisja spoza tych grup liczy się tylko w Mix.
- **Oznaczenia w komórkach pasm:** litery grup emisji C (CW), D (Data), P (Phone). Zielona litera oznacza, że któreś QSO w tej grupie na tym paśmie ma potwierdzenie uznawane przez dyplom. Pomarańczowa oznacza QSO bez takiego potwierdzenia. `.` oznacza brak QSO.
- **Pasma:** każdy dyplom ma stały zestaw kolumn. Pasma spoza zestawu, na których są QSO liczone w dyplomie, dochodzą jako dodatkowe kolumny. QSO bez pasma liczy się tylko w kolumnie Razem.
- **Podsumowanie i Razem:** wiersze CW, Data, Phone i Mix liczą różne podmioty na każdym paśmie. Kolumna Razem liczy różne podmioty na wszystkich pasmach, więc nie jest sumą wiersza. Podsumowanie nie zależy od filtrów tabeli.
- **Mój znak:** po wyborze znaku wszystkie dyplomy, także VUCC, liczą tylko QSO zrobione pod nim, a potwierdzenia pod innymi znakami się nie liczą.
  - Znak pochodzi z Profilu QSO, a w QSO bez profilu ze znaku stacji zapisanego w QSO.
  - Gdy QSO z profilem ma nadpisany znak stacji, np. z importu, liczy się znak nadpisany.
  - Znaki z dodatkiem, np. SP8ABC i SP8ABC/P, są liczone osobno. Program ich nie łączy, bo zasady zależą od dyplomu.
  - QSO bez znaku stacji liczą się tylko przy pozycji „wszystkie”.
- **Łączności podmiotu:** okno Łączności dyplomu wybiera QSO według tych samych reguł, więc pokazuje dokładnie te, które liczą się do podmiotu pod wybranym znakiem. Nie zawęża ich do grupy emisji ani do potwierdzonych. QSO bez pasma, ale z częstotliwością, należy do pasma tej częstotliwości.

## Dyplomy z pełną listą

Tabela pokazuje całą pulę podmiotów, także tych bez QSO.

| Dyplom | Podmiot | Pole QSO | Pula | Potwierdzenie | Pasma |
|---|---|---|---|---|---|
| DXCC | kraj | DXCC | aktualne kraje z `cty.csv` (bez usuniętych) | LoTW, karta | 160M–6M |
| WAZ | strefa CQ | strefa CQ | 1–40 | LoTW, karta, eQSL | 160M–6M |
| WAC | kontynent | kontynent | AF, AS, EU, NA, OC, SA | LoTW, karta | 160M–6M |
| WAS | stan USA | stan | 50 stanów | LoTW, karta | 160M–6M |

- **DXCC:** QSO z krajem spoza aktualnej listy (np. usuniętym) nie liczy się ani w tabeli, ani w licznikach.
- **WAZ:** strefa pochodzi z QSO, czyli z listy krajów przy zapisie albo z ręcznej poprawki. Strefa spoza 1–40 albo jej brak oznacza, że QSO się nie liczy.
- **WAC:** kontynent pochodzi z QSO. Antarktyda (AN) nie ma wiersza i się nie liczy. QSO bez kontynentu, np. zapisane bez listy krajów, uzupełnia Log → Przelicz DXCC.
- **WAS:**
  - liczy się tylko QSO z krajem DXCC 291 (USA), 6 (Alaska) albo 110 (Hawaje);
  - stan to dwuliterowy kod z pola stanu, bez względu na wielkość liter, a DC liczy się jako MD;
  - QSO z tych krajów z pustym albo nierozpoznanym stanem trafia do licznika „QSO z USA bez stanu” w nagłówku;
  - pole stanu w QSO z innych krajów, np. prowincja z Kanady, nie liczy się.

## VUCC

VUCC liczy różne lokatory korespondentów (cztery znaki, np. JO90) osobno w każdej kategorii. Tabela pokazuje dla kategorii lokatory zrobione (WKD), potwierdzone (CFD), próg i następne wyróżnienie, czyli najniższy poziom większy niż CFD. Obok są mapa i lista lokatorów wybranej kategorii: zielone są potwierdzone, pomarańczowe tylko zrobione.

Mapa obejmuje na początku wszystkie zrobione lokatory kategorii. Kółko myszy ją przybliża (najwyżej do 3 × 3 pól dwuznakowych, np. JO z sąsiadami) i oddala, przeciągnięcie przesuwa, a dwuklik poza zrobionymi lokatorami wraca do całości. Dwuklik na zrobionym lokatorze otwiera jego łączności. Pola dwuznakowe (JO, KO) są podpisane. W lewym dolnym rogu widać nazwę lokatora pod kursorem, także niezrobionego. W samych polach nazwy pojawiają się, gdy okno jest dość szerokie. Kontury lądu są uproszczone, więc brzeg może się trochę rozmijać z siatką lokatorów.

| Kategoria | Próg | Kolejne wyróżnienia |
|---|---:|---|
| 50 MHz (6M), 144 MHz (2M), Satellite | 100 | co 25 |
| 222 MHz (1.25M), 432 MHz (70CM) | 50 | co 10 |
| 902 MHz (33CM), 1296 MHz (23CM) | 25 | co 5 |
| 2.3 GHz (13CM) | 10 | co 5 |
| 3.4, 5.7, 10, 24, 47, 75, 119, 142 i 241 GHz (9CM–1MM), każda osobno | 5 | co 5 |

**Które QSO się liczą:**

- od 1 stycznia 1983 (UTC);
- z propagacją SAT tylko w Satellite, bez względu na pasma i na to, czy jest nazwa satelity;
- poza Satellite bez QSO przez przemiennik (propagacja RPT) i bez QSO z innym pasmem odbioru niż nadawania (`BAND_RX`, a bez niego `FREQ_RX`). Brak danych odbioru oznacza to samo pasmo;
- bez QSO na SUBMM i na pasmach spoza tabeli.

**Który lokator się liczy:** zawsze lokator z QSO. Gdy QSO ma lokatory graniczne (`VUCC_GRIDS`), liczy się każdy z nich. Lokator dwuznakowy (JO) się nie liczy. Lokator jest potwierdzony, gdy któreś zaliczone QSO z nim ma potwierdzenie LoTW albo kartę QSL, także wtedy, gdy potwierdzenie podaje inny lokator albo nie podaje żadnego. Samo eQSL nie wystarcza.

**Gdzie wpisać dane:** propagację, satelitę, pasmo i częstotliwość odbioru oraz lokatory graniczne korespondenta w New QSO (układ Standard, sekcja „Propagacja i odbiór”) albo w Edycji QSO. Własne lokatory graniczne (`MY_VUCC_GRIDS`) w Profilu QSO.

**Karta QSL z innym lokatorem:** popraw lokator w Edycji QSO i zaznacz otrzymaną kartę. Gdy karta podaje kilka lokatorów z granicy pól, wpisz je jako lokatory graniczne. Gdy inny lokator podaje LoTW, Dziennik ma wpis WARN z oboma lokatorami, a QSO się nie zmienia.

**Różnica wobec regulaminu:** ARRL zalicza lokator z potwierdzenia, a OxiLog lokator z logu. Przed zgłoszeniem dyplomu sprawdź QSO z ostrzeżeniem o lokatorze. Pomysł, by lokator z LoTW zastępował lokator w QSO, opisuje [lotw.md](lotw.md#do-rozważenia-lokator-z-lotw-zamiast-lokatora-z-qso).

**Wynik wstępny:** regulamin wymaga, by własne QTH leżały blisko siebie (do 200 km, a od 2.3 GHz w okręgu o średnicy 300 m). OxiLog liczy razem QSO ze wszystkich QTH, więc wynik jest oznaczony jako wstępny.

**QSO do uzupełnienia:** liczba QSO z kategorii VUCC bez lokatora korespondenta albo bez własnego lokatora (`MY_GRIDSQUARE` ani `MY_VUCC_GRIDS`). Każde liczy się raz. Brak własnego lokatora nie odbiera zaliczenia.

Liczba na liście dyplomów to różne lokatory zrobione we wszystkich kategoriach. Gdy odczyt danych z logu się nie uda, zamiast liczb jest komunikat, a Dziennik ma wpis ERROR.

## Dyplomy referencyjne

Tabela pokazuje tylko zrobione referencje, z liczbą QSO i datą pierwszego QSO.

| Dyplom | Pole QSO | Liczniki w nagłówku | Potwierdzenie | Pasma |
|---|---|---|---|---|
| SOTA | SOTA_REF | szczyty, asocjacje (przed „/”), regiony (przed „-”) | LoTW, karta (dyplom nie wymaga QSL) | 160M–70CM |
| POTA | POTA_REF | parki, programy (przed „-”) | LoTW, karta (dyplom nie wymaga QSL) | 160M–70CM |
| WWFF | WWFF_REF | obszary, programy (przed „-”) | LoTW, karta (dyplom nie wymaga QSL) | 160M–70CM |
| IOTA | IOTA | wyspy, kontynenty (przed „-”) | LoTW, karta | 160M–6M |

Pole z kilkoma referencjami rozdzielonymi przecinkiem (np. two-fer POTA `SP-0001,SP-0002`) liczy QSO w każdej z nich. Referencje są porównywane bez względu na wielkość liter.

SOTA, POTA i WWFF zaliczają łączności z dziennika aktywatora bez QSL. Kolor litery w tych dyplomach pokazuje więc tylko, czy masz własne potwierdzenie.

## Czego OxiLog jeszcze nie liczy

Statystyka może różnić się od wyniku wydawcy, bo OxiLog na razie nie sprawdza:

- wyjątków kwalifikacji QSO: pasm i emisji wyłączonych z niektórych dyplomów (np. 60M), łączności przez satelitę i EME (poza VUCC), osobnych kategorii RTTY i SSTV;
- dat granicznych (poza VUCC): QSO sprzed daty, od której dyplom je uznaje, oraz QSO z krajem po jego usunięciu z listy DXCC;
- zgodności z potwierdzeniem: strefy, stanu i kontynentu z potwierdzenia LoTW zamiast z QSO;
- warunków stacji: wymogu, by wszystkie QSO pochodziły z jednego kraju albo z określonego promienia, także zakresu własnych QTH w VUCC;
- w VUCC kategorii Laser i wykluczenia łączności ze stacjami w powietrzu: takie QSO liczą się jak zwykłe;
- kategorii, progów i naklejek poza VUCC (np. DXCC 100, WAZ 5 pasm) ani brakujących podmiotów do następnego progu.

Zakres QTH w VUCC doda zmiana `add-vucc-qth-scope`. Pozostałe zasady mają wejść w zmianie „postęp do dyplomu”, bez kategorii Laser i stacji w powietrzu, których na razie nie planujemy.
