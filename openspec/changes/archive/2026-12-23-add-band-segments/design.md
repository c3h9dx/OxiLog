# Design

## Context

Powód zmiany jest w proposal.md. Stan obecny:

- `Spot.mode` powstaje raz, w `spot::build()`: z komentarza, a potem ze stałej `BAND_PLAN`, która ma luki (np. 7040–7060 i 7200–7300 kHz). Spoty z WSJT-X mają własną emisję.
- `SpotList` trzyma do 1000 spotów z 60 minut. Korzystają z niej Cluster, Band Mapa, skoki, oznaczenia nowości i okno DX-pedition.
- `dupe_key` dla reguły pasmo + emisja porównuje grupę emisji (`mode_group`), a pusta emisja nie pasuje do żadnej grupy.
- `ContestState::spot_mark` daje `call_new` i `multiplier`, bez liczenia punktów. Cluster rysuje je jako czerwony znak i zielony wiersz, Band Mapa jako pomarańczowy i czerwony podpis.
- Skala Band Mapy bierze granice pasma z ADIF (`band_range_for_freq`).

## Goals / Non-Goals

**Goals:**

- Jedno miejsce, w którym spot dostaje emisję i ocenę „w granicach”, żeby okna nie liczyły tego osobno.
- Zmiana tabeli działa od razu także na spoty, które już są na liście.
- Te same dwa oznaczenia zawodów w Clusterze i na Band Mapie, z jednej funkcji.

**Non-Goals:**

- Emisja zastępcza dla spotów z pasm spoza tabeli. Wszystkie zawody z regułą pasmo + emisja (IARU HF, SP DX, PGA-TEST) są na KF, a te pasma tabela obejmuje bez luk.
- Zmiana znaczenia pasma. Tabela ADIF w `band.rs` zostaje bez zmian.
- Pomijanie w skokach stacji, których emisji zawody nie dopuszczają. Do tego służy filtr emisji.

## Decisions

### D1. Tabela w rdzeniu, w ustawieniach tylko różnice

Nowy moduł `crates/core/src/segments.rs` ma strukturę granic jednego pasma (cztery wartości w Hz), tabelę domyślną i funkcje: kontrola poprawności, segment dla częstotliwości, „czy w granicach”. Bez zależności od okien, więc testowalny osobno.

W `Settings` dochodzi mapa pasmo → granice, w której są tylko pasma zmienione przez użytkownika. Brak wpisu znaczy wartość domyślną, więc późniejsza poprawka tabeli domyślnej dotrze do każdego, kto danego pasma nie zmieniał. Przywrócenie domyślnych to wyczyszczenie mapy.

Wartości domyślne w kHz (1. Region IARU):

| Pasmo | Początek | Koniec CW | Koniec cyfrowych | Koniec |
|---|---|---|---|---|
| 160M | 1810 | 1838 | 1843 | 2000 |
| 80M | 3500 | 3570 | 3600 | 3800 |
| 60M | 5351,5 | 5354 | 5354 | 5366,5 |
| 40M | 7000 | 7040 | 7060 | 7200 |
| 30M | 10100 | 10130 | 10150 | 10150 |
| 20M | 14000 | 14070 | 14112 | 14350 |
| 17M | 18068 | 18095 | 18111 | 18168 |
| 15M | 21000 | 21070 | 21151 | 21450 |
| 12M | 24890 | 24915 | 24931 | 24990 |
| 10M | 28000 | 28070 | 28300 | 29700 |
| 6M | 50000 | 50100 | 50100 | 52000 |
| 4M | 70000 | 70100 | 70100 | 70500 |
| 2M | 144000 | 144100 | 144150 | 146000 |

Dwie równe sąsiednie wartości to pusty segment (brak fonii na 30M, brak osobnych cyfrowych na 60M, 6M i 4M).

Rozważone: zapis całej tabeli w ustawieniach (zamraża wartości domyślne z dnia pierwszego zapisu); dopisanie granic do `BANDS` (pomieszałoby plan użytkownika z definicją pasma w ADIF).

### D2. Przynależność do segmentu

CW: od początku do końca CW bez tej wartości. Cyfrowe: od końca CW do końca cyfrowych bez tej wartości. Fonia: dalej. Obie skrajne wartości należą do pasma. Częstotliwość równa końcowi pasma należy do ostatniego niepustego segmentu, żeby 10150,0 kHz było cyfrowe, a nie w fonii, której tam nie ma.

### D3. Kolejność ustalania emisji

1. Emisja podana wprost: nazwa w komentarzu albo emisja z WSJT-X.
2. Typowa częstotliwość FT8 albo FT4.
3. Segment z tabeli: CW, `DIGI` albo SSB.
4. Pasmo spoza tabeli albo brak pasma: emisja pusta, jak dziś.

Lista z punktu 2 jest stałą w rdzeniu (częstotliwości radia w kHz):

- FT8: 1840, 3573, 5357, 7074, 10136, 14074, 18100, 21074, 24915, 28074, 50313, 70154, 144174
- FT4: 3575, 7047,5, 10140, 14080, 18104, 21140, 24919, 28180, 50318, 144170

Spot pasuje, gdy leży od częstotliwości radia do 3 kHz powyżej, bo spotter podaje albo częstotliwość radia, albo sygnału. Gdy okna się nakładają (3573 i 3575), wygrywa najwyższa częstotliwość radia nieprzekraczająca spotu. Punkt 2 stoi przed tabelą, bo 7074, 5357, 50313 i 144174 leżą w segmencie fonii.

Rozważone: tylko dokładna częstotliwość radia (spoty na 7075,3 dostałyby SSB); pominięcie punktu 2 (każdy FT8 bez komentarza na 40 m byłby SSB).

### D4. `Spot` zna emisję podaną wprost, a `SpotList` ustala resztę

`Spot` dostaje pole z emisją podaną wprost (komentarz, WSJT-X) i pole „w granicach”. `mode` pozostaje emisją do użycia przez resztę programu. `SpotList` trzyma bieżącą tabelę: przy dodaniu spotu ustala `mode` i „w granicach”, a po zmianie tabeli robi to od nowa dla wszystkich spotów. `BAND_PLAN` znika.

Okna czytają gotowe pola, więc żadne nie musi znać tabeli. Oznaczenia trybu Standard są zapamiętane po id spotu, dlatego zmiana tabeli musi ustawić `marks_stale`.

Rozważone: liczenie emisji przy każdym użyciu (tabela musiałaby trafić do około dziesięciu miejsc); odrzucanie spotów spoza granic przy odbiorze (po poszerzeniu granic trzeba by czekać na nowe spoty).

### D5. „DIGI” to emisja spotu, nie QSO

`DIGI` nie trafia do katalogu `MODES`, więc nie ma jej na listach wyboru. Zachowanie:

- `mode_group("DIGI")` daje już dziś grupę cyfrową, więc duplikaty i oznaczenia trybu Standard działają bez zmian.
- Dozwolone emisje zawodów: `DIGI` pasuje, gdy definicja dopuszcza choć jedną emisję cyfrową. Zwykłe `allows_mode` odrzuciłoby ją np. w zawodach RTTY.
- Filtr Band Mapy: `DIGI` pasuje do grupy Cyfrowe i do każdej pojedynczej emisji cyfrowej, na tej samej zasadzie co SSB do USB i LSB.
- Wybranie spotu (Cluster, Band Mapa, skok): emisja przekazywana do New QSO i radia jest pusta, więc zmienia się tylko częstotliwość. Bieżąca emisja zostaje zawsze, także gdy jest to CW albo fonia.

Rozważone: podstawienie RTTY albo pierwszej cyfrowej emisji zawodów, gdy bieżąca nie jest cyfrowa. Odrzucone, bo program zapisałby do logu emisję, której nikt nie podał. Pozostawienie emisji to dzisiejsze zachowanie dla spotu bez emisji.

### D6. Ukrywanie spotów spoza granic

- Cluster: dodatkowy warunek w filtrze listy.
- Band Mapa i skok: warunek w `visible_spots` i `next_station`, po wyborze najnowszego spotu stacji. Stacja, która przeszła z 7150 na 7225, znika więc ze skali, a nie wraca na 7150. Tak samo działa dziś spot spoza widocznego zakresu.
- Czyszczenie Band Mapy obejmuje też spoty ukryte przez granice, tak jak ukryte przez filtr emisji.
- Okno DX-pedition liczy nadal wszystkie spoty: jego specyfikacja mówi o spotach ukrytych filtrami, a informacja „ekspedycja nadaje” jest prawdziwa niezależnie od granic.
- Konsola serwera pokazuje nadal wszystkie linie.
- Spoty z pasm spoza tabeli i spoty bez pasma są zawsze w granicach.

### D7. Band Mapa w granicach i moja częstotliwość poza nimi

`band_of` zwraca granice z tabeli, a dla pasm spoza niej z ADIF. Z tego wynika zakres skali, największa rozpiętość i to, że kliknięcie nie przestroi radia poza granice.

Gdy radio stoi poza granicami, ale w paśmie (np. 7225 kHz), skala zatrzymuje się na bliższej granicy, a znacznik stoi na jej krańcu z prawdziwą częstotliwością w opisie. Dzięki temu operator widzi stacje i może do nich skoczyć.

Rozważone: komunikat zamiast skali. Odrzucone, bo chwilowe wyjście za granicę zabierałoby całą Band Mapę.

### D8. Punkty spotu

`SpotMark` ma pola „da punkty” i „nowy mnożnik”. Pierwsze zastępuje `call_new` i wymaga: stacja nie jest duplikatem, zawody dopuszczają łączność, a `score::evaluate` nie daje `Value(0)`. Dane własnej stacji (znak, kraj, strefy) pochodzą z aktywnego profilu i idą przez istniejącą funkcję `own`, żeby punkty spotu i podsumowania liczyły się z tych samych wartości.

- Definicja bez `scoring` albo wynik `Missing` (np. IARU HF, gdzie punkty zależą od odebranej wymiany): stacja liczy się jako dająca punkty. Ukrycie koloru przy braku danych kosztowałoby operatora łączność.
- Oba oznaczenia są niezależne. Stacja z własnego kraju w CQ WW, która da mnożnik i 0 punktów, ma zieleń i zwykły tekst.

### D9. Rysowanie na Band Mapie

W trybie Contest podpis stacji dającej punkty jest czerwony (`Mark::New`), a mnożnik ma zieloną ramkę wokół podpisu. Pomarańczowy w zawodach znika. Ramka ma szerokość zmierzonego tekstu (jak `map.rs::draw_label`) i wysokość mniejszą od `LABEL_H`, żeby ramki sąsiednich podpisów się nie stykały. Kolor pochodzi z zieleni motywu i ma mieć kontrast z tłem okna w obu wyglądach.

Zaznaczony spot zachowuje kolor zaznaczenia, a spot starszy niż 15 minut blady podpis. Ramka jest rysowana w obu przypadkach i nie blednie, bo mnożnik jest wart uwagi niezależnie od wieku spotu.

### D10. Karta QRG

Wiersz na pasmo, cztery pola w kHz (zapis liczb jak w polu częstotliwości New QSO) i jeden przycisk przywracania całej tabeli. Teksty wpisywane w polach są osobno od ustawień. Wiersz zaczyna obowiązywać, gdy wszystkie cztery wartości są poprawne: liczby w zakresie pasma ADIF, w kolejności niemalejącej, początek mniejszy od końca. Do tego czasu działają poprzednie granice, a błędne pole ma czerwoną ramkę i komunikat pod wierszem. Po opuszczeniu karty niedokończone wpisy przepadają.

Bez osobnego „Zapisz”, bo ustawienia programu działają od razu. Wpisywanie „7200” przechodzi przez wartości spoza pasma, więc pośrednie stany prawie nigdy nie zadziałają.

### D11. Dziennik

Wpis przy każdym znaku zaśmieciłby Dziennik. Karta zapamiętuje tabelę z chwili otwarcia, a przy opuszczeniu karty, zamknięciu Ustawień albo programu powstaje jeden wpis INFO na zmienione pasmo. Przywrócenie domyślnych ma własny wpis INFO. Niepoprawne granice w pliku ustawień dają WARN przy starcie i wartości domyślne dla tego pasma; reszta pliku działa.

Na macOS systemowa pozycja menu „Zakończ” kończy proces bez udziału programu, więc wpis by nie powstał. Pozycja jest teraz zwykłym poleceniem z Cmd+Q i kończy program tak samo jak zamknięcie okna głównego.

## Risks / Trade-offs

- [Stacja SSB na 7074–7077 kHz bez komentarza dostanie FT8 i zniknie przy filtrze Fonia] → Nazwa emisji w komentarzu ma pierwszeństwo; ograniczenie opisane w README.
- [Domyślne granice Regionu 1 ukryją spoty stacji z Ameryki na 7200–7300 i 3800–4000 kHz] → Wybór użytkownika; granice zmienia się na karcie QRG, a spoty wracają od razu. README podaje ten przykład.
- [Segment powyżej fonii (np. cyfrowe 50300–50400) nie mieści się w układzie CW, cyfrowe, fonia] → FT8 i FT4 rozpoznaje lista z D3; reszta wymaga komentarza.
- [Spot FM bez komentarza na 29600 dostanie SSB, dotąd nie miał emisji] → Grupa Fonia się zgadza; komentarz „FM” ma pierwszeństwo.
- [Ukryte spoty zajmują miejsce w limicie 1000] → Limit dotyczy 60 minut ruchu i dziś też obejmuje spoty ukryte filtrem pasma.
