# Dyplomy krótkofalarskie w OxiLog

Reguły liczenia postępu w DXCC, WAC, WAS, CQ WAZ i VUCC, zweryfikowane 19 grudnia 2026 r. Na końcu opisano także SOTA. Co z tych reguł liczy dziś okno Dyplomy, opisuje [awards.md](awards.md).

## Co ma liczyć aplikacja

| Program | Jednostka licznika | Podstawowy próg | Zakres własnej stacji |
|---|---|---:|---|
| DXCC (ARRL) | Podmiot DXCC korespondenta | 100 | Jeden własny podmiot DXCC |
| WAC (IARU) | Kontynent korespondenta | 6 | Jeden własny kraj lub odrębne terytorium |
| WAS (ARRL) | Stan USA korespondenta | 50 | Wybrane lokalizacje stacji, maks. 50 mil między każdą parą |
| CQ WAZ (CQ, menedżer N4BAA) | Strefa CQ korespondenta | 40 | Jeden własny podmiot DXCC |
| VUCC (ARRL) | Czteroznakowy lokator Maidenhead korespondenta | 5–100 zależnie od pasma lub kategorii Satellite | Maks. 200 km między każdą parą QTH dla 50–1296 MHz i Satellite. Dla kategorii od 2,3 GHz jedno QTH w okręgu o średnicy 300 m |

- **Zrobione (WKD)** to liczba unikalnych jednostek z co najmniej jednym QSO spełniającym warunki kategorii. **Potwierdzone (CFD)** ma dodatkowy warunek odpowiedniego potwierdzenia tego samego QSO. **Zaliczone przez wydawcę** to osobny stan, możliwy do pokazania, gdy OxiLog ma dane o przyznanym kredycie. Próg w tabeli odnosi się do kwalifikujących się potwierdzeń lub oficjalnych kredytów, zależnie od dyplomu.
- W zwykłej kolumnie **Razem** licz unię jednostek z pasm w danej kategorii. Podmiot zrobiony na dwóch pasmach daje 1 w Razem i 1 w każdej z dwóch kolumn. W Challenge i 5BWAZ jednostką jest para `(pasmo, podmiot/strefa)`, więc ta sama jednostka geograficzna na dwóch pasmach daje 2.
- Na ekranie dyplomu wielopasmowego pokaż licznik i braki na każdym wymaganym paśmie. Dla 5BDXCC, 5BWAC, 5BWAS i 10BDXCC warunek trzeba spełnić na każdym paśmie osobno. Trident i Triple Play mają analogiczny warunek dla każdej z trzech grup emisji.
- Warunki pasma, emisji, propagacji, daty i lokalizacji stosuj do QSO przed deduplikacją. Do wyniku CFD dodaj jednostkę tylko wtedy, gdy przynajmniej jedno takie QSO ma właściwe potwierdzenie. Pole wymagane przez daną kategorię, którego brakuje lub którego nie da się wiarygodnie ustalić, oznacz jako brak danych do weryfikacji. Do okien ważności używaj daty QSO w UTC.
- W dalszych tabelach **pięć pasm** oznacza 80, 40, 20, 15 i 10 m. **Dziesięć pasm** oznacza 160, 80, 40, 30, 20, 17, 15, 12, 10 i 6 m.

## DXCC — DX Century Club

Klucz to numer podmiotu z listy ARRL. Jeden podmiot może mieć kilka prefiksów. Lista historyczna `Deleted` zawiera okresy zaliczalności. Podstawowe kategorie mogą korzystać z historycznych podmiotów na zasadach danej kategorii. ARRL w opisie tej listy wprost odsyła do reguły I.1(a–q). Dla formuł wymagających aktualnych podmiotów używaj listy `Current`. [Listy ARRL](https://www.arrl.org/country-lists-prefixes)

| Kategoria | Co liczyć | Próg |
|---|---|---|
| Mixed, CW, Phone, Digital | Różne podmioty w danej kategorii, łącznie z dopuszczonych pasm | 100 w każdej kategorii |
| Jednopasmowy | Różne podmioty na danym paśmie, łącznie z różnych emisji | 100 na wybranym paśmie |
| Satellite | Różne podmioty z łączności satelitarnych, łącznie z pasm i emisji | 100 |
| 5-Band DXCC | Aktualne podmioty na każdym z pięciu pasm | 100 na każdym. Dalsze wyróżnienia za 160, 30, 17, 12, 6 i 2 m |
| DXCC Challenge | Pary `(pasmo, aktualny podmiot)` na dziesięciu pasmach | 1000 par. Dalsze poziomy co 500 |
| Honor Roll / #1 Honor Roll | Aktualne podmioty osobno dla Mixed, CW, Phone i Digital | Odpowiednio `N − 9` i `N`, gdzie `N` to rozmiar aktualnej listy ARRL |
| Trident | Aktualne podmioty w CW, Phone i Digital, zweryfikowane przez LoTW | Po 100 w każdej grupie. Wyższe progi 200, 300 i Honor Roll również w każdej grupie |
| 10-Band DXCC | Podmioty na każdym z dziesięciu pasm według kredytów DXCC widocznych w LoTW | 100 na każdym paśmie |

Dyplomy jednopasmowe obejmują dziesięć pasm zdefiniowanych wyżej oraz 2 m, 70 cm, 23 cm, 13 cm i 3 cm. Widok statystyk może mieć dodatkowe kolumny. Do wyniku DXCC 60 m jest wykluczone także w Mixed, CW, Phone i Digital. Kontakty przez satelitę mają oddzielną kategorię. Łączności przez przemienniki i łączności ze stacjami na statkach lub w powietrzu co do zasady odpadają. Szczegóły wyjątków i wyróżnień za kolejne podmioty są w sekcji I regulaminu. [Regulamin ARRL DXCC](https://www.arrl.org/dxcc-rules), [FAQ kategorii DXCC](https://www.arrl.org/dxcc-award-information)

CW w kategorii CW liczy się od 1 stycznia 1975 r. Dla Mixed, Phone, Digital i dyplomów pasmowych ogólna data graniczna to 15 listopada 1945 r., a dla Satellite 1 marca 1965 r. Cyfrowa fonia trafia do Phone, emisje takie jak FT8, FT4 i RTTY do Digital. ARRL w FAQ zalicza SSTV do Phone. Przy pełnej obsłudze starych logów uwzględnij okna ważności podmiotu i historyczne wyjątki dla cross-mode w Phone/CW. [Regulamin ARRL DXCC](https://www.arrl.org/dxcc-rules), [FAQ kategorii DXCC](https://www.arrl.org/dxcc-award-information)

Standardowe DXCC uznaje LoTW i oryginalne karty QSL, które mają osobne ścieżki zgłoszenia. Trident wymaga weryfikacji w LoTW, QSO od 1 listopada 1976 r. i pominięcia satelitów. W 10BDXCC karty mogą dać kredyt po sprawdzeniu i zaliczeniu przez ARRL, gdy kredyt jest widoczny w połączonym koncie LoTW. Sama flaga odbioru karty w OxiLog nie wystarcza do wyniku żadnej z tych dwóch plakiet. [DXCC i LoTW](https://www.arrl.org/dxcc-and-lotw-faq), [Trident](https://www.arrl.org/dxcc-trident-award), [10-Band DXCC](https://www.arrl.org/10-band-dxcc), [Kredyty DXCC w LoTW](https://lotw.arrl.org/lotw-help/developer-query-dxcc-credits/?lang=en)

## WAC — Worked All Continents

| Kategoria | Co liczyć | Próg |
|---|---|---|
| Basic | Kontynenty łącznie z dopuszczonych pasm i emisji | 6 |
| CW, Phone, Image, Digital, Satellite | Kontynenty osobno dla każdej kategorii z formularza | 6 w każdej kategorii |
| Wyróżnienia | Kontynenty m.in. dla 1,8 MHz, 3,5 MHz, 50 MHz, 144 MHz, 432 MHz, 1296 MHz lub QRP zgodnie z formularzem | 6 w danym wariancie |
| 5-Band WAC | Kontynenty na każdym z pięciu pasm. Emisje można mieszać | 6 na każdym paśmie. Późniejsze wyróżnienia za pozostałe pasma z wyjątkiem 60 m, bez wyróżnień za emisję |

Klucz kontynentu należy do zbioru `AF, AS, EU, NA, OC, SA`. Antarktyda (`AN`) jest poza tym zbiorem. Punktem odniesienia jest przypisanie z listy ARRL wskazanej przez program WAC. Dla obszarów przy granicy kontynentów sprawdzaj rzeczywiste QTH oraz udokumentowane wyjątki. Wszystkie QSO do jednego zgłoszenia pochodzą z tego samego kraju lub odrębnego terytorium operatora. [Program IARU](https://www.iaru.org/on-the-air/operating-awards/), [WAC w ARRL](https://www.arrl.org/wac), [Reguły WAC publikowane przez WIA](https://www.wia.org.au/members/wiadxawards/wac/)

Przy ścieżce ARRL formularze przewidują sprawdzone karty QSL albo wskazanie zaliczonych QSO na koncie DXCC. Dopasowanie w LoTW może prowadzić do WAC po zaliczeniu na koncie DXCC. WIA od 2024 r. przyjmuje również LoTW i eQSL w swojej ścieżce. W OxiLog regułę potwierdzeń powiąż z wybraną ścieżką zgłoszenia. Formularz podstawowy zawiera także pole innych wyróżnień, więc jego przykłady pasm nie stanowią zamkniętej listy. [Formularz WAC](https://www.arrl.org/files/file/DXCC/WAC_Application_May_2023.pdf), [Formularz 5BWAC](https://www.arrl.org/files/file/DXCC/5_Band_WAC_App_May_2023.pdf), [Instrukcja RSGB dotycząca LoTW](https://www.rsgbshop.org/acatalog/PDF/WAC_and_LoTW.pdf#page=1), [Ścieżka WIA](https://www.wia.org.au/members/wiadxawards/wac/)

## WAS — Worked All States

| Kategoria | Co liczyć | Próg |
|---|---|---|
| Mixed, Phone, CW, Digital, RTTY | Stany osobno dla każdej kategorii, łącznie z pasm | 50 w każdej kategorii |
| Wyróżnienia pasmowe | Stany dla danej kategorii na danym paśmie | 50. Bez 60 m, dla Phone dodatkowo bez wyróżnienia na 30 m |
| Wyróżnienia Digital | Stany w konkretnej emisji, np. FT8, FT4, JT65, FSK441, PSK31, RTTY | 50 w każdej emisji |
| Satellite | Stany z łączności satelitarnych, łącznie z różnych emisji | 50 |
| 5-Band WAS | Stany na każdym z pięciu pasm w Mixed | 50 na każdym. Wyróżnienia za inne pasma z wyjątkiem 60 m |
| Triple Play | Stany w każdej z grup CW, Phone i Digital. Tylko LoTW, QSO od 1 stycznia 2009 r. UTC | 50 w każdej grupie, czyli 150 par `(stan, grupa emisji)` |

Stan pochodzi z QTH korespondenta w danym QSO. Alaska i Hawaje wchodzą do puli 50 stanów. Dystrykt Kolumbii można zaliczyć jako Maryland (`DC → MD`), co daje jeden kredyt razem z Maryland. Terytoria USA są poza pulą. Wszystkie własne lokalizacje w danym wyniku muszą spełniać warunek odległości parami. Sama odległość od wspólnego punktu nie gwarantuje spełnienia warunku. Przemienniki i inne aktywne przekaźniki odpadają, a satelity mają osobną kategorię. Dla całego WAS odpada 60 m. Standardowy WAS dopuszcza LoTW lub pisemne potwierdzenia. W LoTW stan musi pochodzić z potwierdzenia. [Regulamin ARRL WAS](https://www.arrl.org/was/), [Triple Play](https://www.arrl.org/triple-play), [Wymagane dane w potwierdzeniach LoTW](https://lotw.arrl.org/lotw-help/key-concepts/?lang=en)

Osobne warianty pasmowe z wyróżnieniami za emisję obejmują m.in. 2190 m, 630 m, 160 m, 6 m, 2 m, 1,25 m, 70 cm (w tym 432 MHz), 33 cm, 23 cm i 13 cm. Pełny wykaz jest w pkt 9 regulaminu. RTTY daje postęp zarówno w Digital, jak i w osobnym RTTY. Szczegółowe wyróżnienie wymaga potwierdzenia konkretnej emisji. Dopasowanie tylko na poziomie grupy DATA jest za mało precyzyjne, by przypisać kredyt np. do FT8. [Regulamin ARRL WAS](https://www.arrl.org/was/), [Formularz WAS](https://www.arrl.org/files/file/Worked%20All%20States/WAS_Application_Form.pdf), [Dopasowanie emisji w LoTW](https://lotw.arrl.org/lotw-help/frequently-asked-questions)

## CQ WAZ — Worked All Zones

Klucz to strefa CQ korespondenta od 1 do 40 (`CQZ`). Punktem odniesienia jest mapa stref CQ i faktyczne QTH korespondenta. Jedno państwo lub podmiot DXCC może mieć kilka stref CQ. Do identyfikacji własnej lokalizacji użyj `MY_DXCC`. Wszystkie QSO w danym zgłoszeniu muszą pochodzić z jednego własnego podmiotu. W aplikacji zachowaj także tryb pracy lokalnej lub zdalnej, jeżeli ma rozpoznawać warianty Traditional, Remote i All-Remote. [Regulamin CQ WAZ, sierpień 2026, §§ 2–4](https://n4baa.com/9_Rules.pdf), [Zakres konta WAZ w LoTW](https://lotw.arrl.org/lotw-help/waz-setup/?lang=en)

| Kategoria | Co liczyć | Próg | Początek okna wg regulaminu |
|---|---|---:|---|
| Mixed, AM, SSB, CW, RTTY | Strefy z różnych pasm, osobno w każdej kategorii | 40 | 1945-11-14 |
| SSTV | Strefy z SSTV | 40 | 1973-01-01 |
| Digital | Strefy z emisji cyfrowych, z wyłączeniem RTTY | 40 | 2000-01-01 |
| Jednopasmowe 80, 40, 20, 15, 10 m | Strefy na jednym paśmie w jednej kategorii emisji, np. CW lub Digital. Brak wariantu Mixed | 40 | 1973-01-01 |
| Jednopasmowe 30, 17, 12 m | Jak wyżej, na wybranym paśmie WARC | 40 | 1991-01-01 |
| 160 m | Mixed na 160 m | 30 | 1975-01-01 |
| 6 m | Mixed na 6 m | 25 | 1973-01-01 |
| EME, Satellite | Strefy osobno dla każdego rodzaju propagacji, z różnych pasm | 25 | EME 1973-01-01, Satellite 1989-01-01 |
| 5-Band WAZ | Pary `(pasmo, strefa)` na pięciu pasmach, Mixed | 150 na start, 200 komplet | 1979-01-01 Traditional, 2015-01-01 Remote i All-Remote |

Kategoria Digital obejmuje kombinację emisji cyfrowych. Wariant jednopasmowy może być Digital, czego przykłady są w wynikach publikowanych przez menedżera. Nie należy traktować ogólnej grupy Phone jako kategorii jednopasmowej ani RTTY jako części Digital WAZ. [Regulamin CQ WAZ, § 4](https://n4baa.com/9_Rules.pdf), [Wyniki CQ WAZ z marca 2026](https://www.n4baa.com/March%202026.pdf#page=4)

5BWAZ wymaga wcześniej przyznanego dowolnego WAZ za 40 stref. Wynik 150 może mieć nierówny rozkład między pasmami. Przy 200 muszą być wszystkie 40 stref na każdym z pięciu pasm. Kolejne zgłoszenia są przewidziane co 10 par po osiągnięciu poziomu 150, a naklejka za komplet przy 200. Regulamin podaje poziomy 35, 36, 37, 38, 39 i 40 dla 160 m, 6 m, EME i Satellite. [Regulamin CQ WAZ, §§ 4 i 7](https://n4baa.com/9_Rules.pdf)

WAZ dopuszcza LoTW, oryginalne karty QSL i eQSL składane zgodnie z procedurą menedżera. Procedura z § 9 dla zgłoszeń wyłącznie przez eQSL wskazuje komplet 40 stref. Dla niższych progów i wyróżnień warunki ścieżki zgłoszenia trzeba sprawdzić osobno. Flaga odbioru eQSL w OxiLog sygnalizuje możliwe potwierdzenie. Do CFD według regulaminu trzeba mieć podstawę do uznania go w procedurze WAZ. Dla LoTW użyj strefy z potwierdzenia, jeśli jest dostępna. Strefa ustalona z prefiksu może zasilić szacunek WKD, a rozbieżność z potwierdzeniem wymaga rozstrzygnięcia. Specjalne przypadki, np. wybór jednej z dozwolonych stref dla stacji na biegunie południowym, wymagają jawnego przypisania. [Regulamin CQ WAZ, §§ 3, 5, 8 i 9](https://n4baa.com/9_Rules.pdf), [Kredyty CQ WAZ w LoTW](https://lotw.arrl.org/lotw-help/waz-award-credit/?lang=en)

## VUCC — VHF/UHF Century Club

Licz różne czteroznakowe lokatory Maidenhead w obrębie wybranego zbioru własnych QTH i osobno dla każdego pasma oraz kategorii Satellite. Emisje można mieszać. VUCC nie ma wspólnego progu dla sumy pasm ani wyróżnień za konkretną emisję. Jeśli widok pokazuje kolumnę **Razem**, jest to statystyka logu. [Regulamin ARRL VUCC, pkt 1–6](https://www.arrl.org/files/file/Awards/VUCC_Rules.pdf)

| Pasmo lub kategoria | Próg CFD w każdej kategorii | Kolejne wyróżnienia |
|---|---:|---:|
| 50 MHz (6 m), 144 MHz (2 m), Satellite | 100 | Co 25 |
| 222 MHz (1,25 m), 432 MHz (70 cm) | 50 | Co 10 |
| 902 MHz (33 cm), 1296 MHz (23 cm) | 25 | Co 5 |
| 2,3 GHz (13 cm) | 10 | Co 5 |
| 3,4, 5,7, 10, 24, 47, 75, 119, 142 i 241 GHz oraz Laser od 300 GHz | 5 | Co 5 |

Do VUCC zaliczaj QSO od 1 stycznia 1983 r. Łączności przez satelitę przypisuj do Satellite niezależnie od pasm uplinku i downlinku. Poza Satellite odpadają QSO cross-band i przez aktywne przemienniki. Stacje na statkach są dopuszczone, a stacje na pokładzie statków powietrznych w locie są wykluczone. Dla 50–1296 MHz i Satellite każda para własnych QTH musi być oddalona o najwyżej 200 km. Dla kategorii od 2,3 GHz wszystkie własne pozycje muszą się zmieścić w jednym okręgu o średnicy 300 m. Do weryfikacji użyj dokładnych współrzędnych lub ręcznie zweryfikowanego zbioru QTH. Sam czteroznakowy lokator zwykle jest zbyt mało precyzyjny. [Regulamin ARRL VUCC, pkt 2–6](https://www.arrl.org/files/file/Awards/VUCC_Rules.pdf), [Konfiguracja konta VUCC w LoTW](https://lotw.arrl.org/lotw-help/vucc-setup/?lang=en)

Znormalizuj lokator do wielkich liter i po walidacji zachowaj pierwsze cztery znaki, np. `JO90ab → JO90`. Samo pole `JO` ma zbyt małą dokładność. Jedno QSO może dać dwa lub cztery różne lokatory, gdy stacja korespondenta fizycznie zajmuje oba sąsiednie pola na granicy lub wszystkie cztery pola na ich styku. ADIF zapisuje tę listę w `VUCC_GRIDS`, a po stronie własnej stacji w `MY_VUCC_GRIDS`. Jeśli źródło dostarcza jednocześnie pojedynczy lokator i listę, sprawdź ich zgodność i licz każdy czteroznakowy lokator raz. Sprzeczne lub nieprawidłowe dane oznacz do weryfikacji. [Regulamin ARRL VUCC, pkt 4](https://www.arrl.org/files/file/Awards/VUCC_Rules.pdf), [ADIF 3.1.8](https://www.adif.org/318/ADIF_318.htm)

Do CFD używaj lokatorów z potwierdzenia LoTW (`GRIDSQUARE` lub `VUCC_GRIDS`) albo ze sprawdzonej karty QSL. Jeśli karta nie podaje lokatora, regulamin pozwala ustalić go z dokładnego adresu na karcie. Dopasowanie LoTW bez lokatora korespondenta może zostawić wpis w WKD na podstawie lokatora z logu. Samo eQSL nie daje kredytu VUCC. [Regulamin ARRL VUCC, pkt 7](https://www.arrl.org/files/file/Awards/VUCC_Rules.pdf), [Dane QSL zwracane przez LoTW](https://lotw.arrl.org/lotw-help/developer-query-qsos-qsls/), [Zgłaszanie kredytów VUCC](https://lotw.arrl.org/lotw-help/vucc-award-credit/)

**Jak liczy OxiLog.** Program świadomie odchodzi od regulaminu w kilku miejscach ([awards.md](awards.md#vucc)):

- Do WKD i CFD liczy się lokator zapisany w QSO, a gdy QSO ma `VUCC_GRIDS`, każdy lokator z tej listy. Potwierdza go LoTW albo karta QSL, także wtedy, gdy potwierdzenie podaje inny lokator albo nie podaje żadnego. Gdy LoTW podaje inny lokator, Dziennik dostaje ostrzeżenie, a QSO się nie zmienia. Lokator z karty wpisuje operator w Edycji QSO.
- Zakres własnych QTH nie jest sprawdzany, dlatego wynik jest oznaczony jako wstępny. Wybór zakresu doda zmiana `add-vucc-qth-scope`.
- Kategorii Laser nie ma, a QSO ze stacjami w powietrzu liczą się jak zwykłe, bo ADIF nie ma pól, które by je jednoznacznie wskazywały.

## SOTA — Summits on the Air

W aktualnym widoku OxiLog dla łowcy jednostką jest pełna referencja korespondenta `SOTA_REF`, np. `SP/BZ-001`. Pokaż liczbę różnych szczytów, asocjacji (`SP`) i regionów (`SP/BZ`), a dla szczytu liczbę QSO, datę pierwszego QSO w UTC oraz pasma i grupy emisji. Znormalizuj wielkość liter i pomiń duplikat tej samej referencji w jednym QSO. `MY_SOTA_REF` opisuje własną aktywację. Oba pola są potrzebne przy łącznościach Summit-to-Summit. [ADIF 3.1.8](https://www.adif.org/318/ADIF_318.htm)

Liczba różnych szczytów w OxiLog to statystyka logu. Wynik dyplomowy łowcy wykorzystuje wartość punktową szczytu i przyznaje ją raz na szczyt na dobę UTC. Łowca zapisuje łączności w bazie SOTA i do tych punktów nie potrzebuje LoTW ani karty QSL. Osobne liczniki dla aktywatora i Summit-to-Summit wymagają reguł właściwych tym kategoriom oraz katalogu szczytów. [SOTA General Rules 1.21, §§ 3.7–3.13](https://www.sota.org.uk/Joining-In/General-Rules)

## Dane do liczenia w OxiLog

| Dane | Co jest w OxiLog i czego potrzebuje licznik |
|---|---|
| Podmiot, kontynent i strefa korespondenta | `Qso.dxcc` przechowuje pola `DXCC`, `CONT`, `CQZ` i `ITUZ`. `WorkedRow` ma numer DXCC, CQZ i kontynent, z którego liczony jest WAC. Do zakresów historycznych DXCC potrzebne są jeszcze oficjalne okresy zaliczalności. `cty.csv` służy dziś do rozpoznawania podmiotów i prefiksów. |
| Stan korespondenta | `Qso.state` jest też w `WorkedRow`. Okno Dyplomy sprawdza kod według listy 50 stanów i podmiotu korespondenta, z uwzględnieniem AK, HI i DC. Do formalnego wyniku potrzebny jest jeszcze stan z danych źródłowych potwierdzenia. Potwierdzenie z LoTW uzupełnia tylko pusty stan w QSO. |
| Lokatory VUCC | `Qso.grid` przechowuje `GRIDSQUARE`, `Qso.prop` pole `VUCC_GRIDS`, a pola stacji `MY_VUCC_GRIDS` (z profilu albo nadpisane w QSO). Osobny odczyt `VuccRow` niesie lokatory obu stron, pasmo i częstotliwość, propagację, dane odbioru i potwierdzenie każdego QSO. Lokator z LoTW uzupełnia tylko puste pole w QSO i nie jest przechowywany osobno. Do cross-band służy `BAND_RX`, a bez niego pasmo z `FREQ_RX`. Do oceny zakresu własnej stacji potrzebne są jeszcze zweryfikowane QTH (`add-vucc-qth-scope`). |
| Własna lokalizacja | Efektywne `MY_DXCC` i `MY_GRIDSQUARE` można odczytać z QSO oraz jego profilu. `WorkedRow` nie niesie tych pól. WAS potrzebuje lokalizacji wystarczająco dokładnych do weryfikacji limitu 50 mil lub ręcznie zweryfikowanego zbioru QTH. Sam znak czy identyfikator profilu nie wystarcza do przypisania lokalizacji. |
| Emisja i pasmo | `WorkedRow` zachowuje emisję i pasmo. Import OxiLog może zachować podemisję jako wartość `mode`, np. FT8. Kategorie dyplomowe potrzebują jawnego mapowania konkretnych emisji. Obecne `mode_group()` klasyfikuje SSTV oraz wszystkie niepuste nierozpoznane emisje jako Digital, co rozbiega się np. z DXCC Phone i CQ WAZ SSTV. |
| Propagacja i czas | `Qso.prop` przechowuje `PROP_MODE` (m.in. SAT i EME) i `SAT_NAME`. VUCC używa propagacji i czasu każdego QSO z `VuccRow`. Pozostałe dyplomy liczą z `WorkedRow`, który nie przenosi propagacji, a `first` to minimum czasu całej grupy, bez powiązania z QSO mającym potwierdzenie. Do reguł z datami granicznymi lub punktacji dziennej SOTA potrzebne są dane sprzed tej agregacji. |
| Źródło i szczegóły potwierdzenia | `Qso.qsl` rozróżnia LoTW, eQSL i kartę. `WorkedRow.confirmed` skleja LoTW z kartą. Zachowaj źródło danego QSO, dane z potwierdzenia wymagane przez kategorię i ewentualny osobny kredyt (`CREDIT_GRANTED` w ADIF lub dane od wydawcy). |
| Referencja SOTA | `WorkedRow.refs.sota_ref` wystarcza do listy odwiedzonych w logu referencji. Punktacja Chaser potrzebuje dodatkowo daty każdego QSO w UTC i katalogu szczytów aktualnego dla tej daty. |

Pola i typy wymiany opisuje [ADIF 3.1.8](https://www.adif.org/318/ADIF_318.htm). Obecne ścieżki OxiLog opisują [model QSO](../crates/core/src/model.rs), [zapytania `worked_summary()` i `vucc_rows()`](../crates/core/src/store.rs), [liczenie VUCC](../crates/core/src/vucc.rs), [mapowanie ADIF](../crates/core/src/adif/map.rs) i [stan okna Dyplomy](../crates/app/src/awards.rs).

### Jak użyć obecnego zestawienia

DXCC w oknie Dyplomy pokazuje dziś macierz bieżących podmiotów z `cty.csv`, z założeniem LoTW lub karta jako CFD, oraz kolumnę 60 m i dodatkowe pasma z logu. WAZ, WAC i WAS mają taką samą macierz, a dla SOTA, POTA, WWFF i IOTA okno pokazuje liczbę różnych referencji z logu. VUCC pokazuje kategorie z progami i mapę lokatorów, z datą graniczną, propagacją i cross-band sprawdzanymi dla każdego QSO. Wszystkie widoki są statystykami logu. Formalny postęp wymaga liczenia z kwalifikujących się QSO według tabel powyżej, a licznik przyznanych kredytów wymaga danych od wydawcy.

Zestawienie do liczenia formalnego może powstawać z rekordów QSO lub z agregatu zachowującego wszystkie wymiary, od których zależy kategoria. Liczenie po imporcie lub zmianie QSO i aktualizacja po dopisaniu QSO powinny dawać ten sam wynik. Jeżeli brakuje źródłowych danych o kwalifikacji, interfejs może pokazać zweryfikowany zakres i liczbę wpisów do sprawdzenia.

### Przykłady do sprawdzenia przy wdrożeniu

| Dane wejściowe | Oczekiwany wynik |
|---|---|
| Dwa potwierdzone QSO z jednym bieżącym podmiotem na 20 m w CW i FT8, trzecie z nim na 40 m w CW | DXCC Mixed razem 1, CW razem 1, Digital razem 1. Challenge 2. |
| Dwa QSO z tym samym podmiotem na tym samym paśmie, dawne potwierdzone oraz nowsze bez potwierdzenia. Tylko nowsze spełnia granicę daty kategorii | WKD 1, CFD 0. |
| DXCC z QSO tylko na 60 m oraz oddzielne QSO przez satelitę z innym podmiotem | Zwykłe DXCC 0, Satellite 1, Challenge 0, przy spełnieniu pozostałych reguł. |
| 100 kwalifikujących się potwierdzeń DXCC na czterech wymaganych pasmach. Na piątym 99, na dodatkowym paśmie 100 | 5BDXCC jeszcze nieosiągnięty. |
| QSO z MD i DC, oba potwierdzone w tym samym dopuszczonym zbiorze QTH | WAS Mixed 1. |
| Dwa WAS QTH oddalone o 60 mil, oba w odległości 30 mil od środka | Nie tworzą jednego dopuszczonego zbioru QTH. |
| Potwierdzone RTTY do strefy CQ 15 i stanu NY | Strefa w WAZ RTTY, poza WAZ Digital. Stan w WAS RTTY i WAS Digital. |
| WAZ ma na pięciu pasmach odpowiednio 40, 35, 30, 25 i 20 stref Mixed | 150 par i próg pierwszego 5BWAZ, jeśli jest już przyznany WAZ za 40 stref i QSO spełniają pozostałe warunki. |
| WAC ma pięć kontynentów i Antarktydę. Szósty wymagany kontynent ma tylko dopasowanie LoTW | Antarktyda nie zwiększa wyniku. W ścieżce ARRL dopasowanie LoTW jest kandydatem do zaliczenia na koncie DXCC. |
| Potwierdzone QSO na 2 m z dwoma sąsiednimi lokatorami `JO90,JO91` oraz inne potwierdzone QSO na 2 m z `JO90ab` | VUCC 2 m ma 2 lokatory CFD. |
| Jedno kwalifikujące się QSO satelitarne 2 m / 70 cm. W logu jest lokator korespondenta, a w potwierdzeniu LoTW go brak | Według regulaminu VUCC Satellite ma 1 WKD i 0 CFD. OxiLog pokazuje 1 WKD i 1 CFD, bo liczy lokator z QSO. QSO nie zwiększa postępu w kategoriach 2 m ani 70 cm. |
| Dwa QSO z tym samym szczytem jednego dnia UTC, trzecie następnego dnia | 1 szczyt i 3 QSO w widoku OxiLog. W SOTA Chaser dwa naliczenia punktów szczytu. |
