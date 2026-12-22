# Design

## Context

Motywacja: proposal.md, „Why”. Stan, który wyznacza rozwiązanie:

- `Spot.mode` to `Option<&'static str>`. Dla spotów z clustera emisję daje komentarz (CW, SSB, FT8, FT4, RTTY, PSK31, JT65, FM, AM; USB i LSB to już SSB), a bez niej część pasma. Dla spotów z WSJT-X daje ją dekod (także JT9, JT4, Q65, FST4, FST4W, MSK144, WSPR). Emisji nie ma głównie w częściach cyfrowych pasm, np. na 14 074 kHz bez słowa „FT8”.
- `oxilog_core::band::mode_group` dzieli emisje na CW, fonię i cyfrowe. Ten sam podział i te same nazwy (`dxcc-group-phone`, `dxcc-group-digital`) ma okno DXCC.
- `shown_spots` (`crates/app/src/bandmap.rs`) wybiera najnowszy spot na pasmo, znak i emisję, a potem odrzuca wyczyszczone. Korzystają z niej skala (`visible_spots`) i warunki aktywności poleceń czyszczenia.
- `with_menu` układa menu podręczne w `stack!` nad płótnem, a miejsce menu jest liczone we współrzędnych płótna.
- `oxilog_core::band::mode_matches` mówi, czy emisja spełnia inną z uwzględnieniem emisji ogólnej ADIF (USB i LSB spełniają SSB). Korzystają z niej zawody.
- Pole emisji w New QSO i Edycji QSO jest tekstowe. Program nie ma dziś żadnej listy emisji.
- Karty Ustawień to `SettingsTab` (`state.rs`) i `settings_contents` (`ui.rs`). Zmiany w `Settings` działają i zapisują się od razu.
- Najmniejsza ramka okna ma 120 px, więc lista musi się zwężać razem z oknem.

## Goals / Non-Goals

**Goals:**

- Dopasowanie spotu do filtra jako czysta funkcja, testowana bez interfejsu.
- Błędna wartość w pliku ustawień nie psuje wczytania pozostałych ustawień.

**Non-Goals:**

- Wspólny mechanizm filtrów dla Band Mapy i okna Cluster.

## Decisions

### D1. Katalog emisji w rdzeniu

`oxilog_core::band` dostaje stałą tablicę `MODES` z nazwami emisji zapisywanymi w QSO, w kolejności pokazywanej operatorowi, i podzbiór domyślny:

- CW: **CW**
- Fonia: **SSB**, USB, LSB, **AM**, **FM**, C4FM, DMR, DSTAR, FREEDV
- Cyfrowe: **FT8**, **FT4**, JS8, **RTTY**, **PSK31**, PSK63, PSK125, **JT65**, JT9, JT4, **Q65**, FST4, **MSK144**, MFSK, OLIVIA, HELL, SSTV

Pogrubione są domyślne. Grupę daje istniejące `mode_group`, więc tablica jej nie powtarza. Nazwy to `MODE` albo `SUBMODE` z ADIF, dlatego Edycja QSO będzie mogła wstawić je do pola bez zamiany.

Rozważone: katalog w `bandmap.rs`. Lista ma służyć też innym oknom. Rozważone też pełne słowniki ADIF: ponad sto pozycji, w większości nieużywanych, zasłoniłoby te potrzebne.

### D2. Zaznaczone emisje i wybrany filtr w ustawieniach

`Settings` dostaje `modes: BTreeSet<String>` z zaznaczonymi emisjami (wartość domyślna z D1) i metodę zwracającą je w kolejności katalogu. To jedyne źródło listy dla wszystkich okien. Nazwy spoza katalogu są pomijane przy odczycie listy.

`BandMapSettings` dostaje `mode_filter: String`: pusty oznacza wszystkie emisje, `PHONE` i `DIGITAL` grupy, a pozostałe wartości to nazwy emisji. Wartość, której nie ma na liście, działa jak pusta. Odznaczenie emisji równej `mode_filter` dodatkowo go czyści, żeby ponowne zaznaczenie nie włączyło po cichu starego filtra.

CW nie ma osobnej pozycji grupy, bo grupa i emisja znaczą to samo. Kolejność na Band Mapie: wszystkie emisje, Fonia, Cyfrowe, potem zaznaczone emisje.

Rozważone: typ wyliczeniowy zapisywany przez serde. Nieznana wartość, np. po zmianie katalogu, byłaby błędem odczytu ustawień. Rozważone też zapisywanie emisji odznaczonych: emisja dodana do katalogu w nowej wersji pojawiałaby się wtedy sama na listach.

Edycja QSO, gdy zacznie używać listy, musi dodać do niej bieżącą emisję edytowanego QSO, jeśli jest odznaczona. To ustalenie dla przyszłej zmiany; ta zmiana tego nie wdraża.

### D3. Filtr tylko przy rysowaniu

Pojedyncza emisja pasuje, gdy `mode_matches` zachodzi w którąkolwiek stronę: spot w SSB nie mówi, która to wstęga, więc pasuje do USB i do LSB. Dopasowanie trafia do `visible_spots`, razem z pasmem i zakresem. `shown_spots` się nie zmienia, więc polecenia czyszczenia i ich aktywność działają na wszystkich emisjach, zgodnie z ich obecnym opisem („wszystkie spoty, które program ma”).

Emisja jest częścią klucza wyboru najnowszego spotu, więc filtr po tym wyborze nie odsłania starszych spotów. Spoty odrzucone przez filtr nie trafiają do rozkładu podpisów i nie zwiększają liczników ▲ i ▼.

### D4. Lista nad skalą

`band_map_window` zwraca kolumnę: `pick_list` na szerokość okna, a pod nią dotychczasowy stos z płótnem i menu. Współrzędne menu nadal dotyczą samego płótna. Lista jest widoczna razem ze skalą; komunikat o nieznanej częstotliwości zostaje bez listy.

Warstwa zamykająca menu podręczne leży tylko nad skalą, dlatego otwarcie listy (`on_open`) też wysyła `BandMapMenu(None)`. Bez tego kliknięcie w listę zostawiałoby menu otwarte, wbrew wymaganiu „Zamykanie menu Band Mapy”.

Rozważone: pozycje filtra w menu podręcznym. Użytkownik poprosił o listę, a ona pokazuje też stale, że filtr jest włączony.

### D5. Karta Emisje

Karta stoi za kartą Cluster. Ma krótki opis, do czego służy lista, i pola wyboru w trzech grupach, zawijane do szerokości okna. Odznaczenie wszystkich jest dozwolone: na Band Mapie zostają wtedy wszystkie emisje i obie grupy.

### D6. Bez wpisów w Dzienniku

Filtr i lista emisji zmieniają tylko to, co program pokazuje. Filtr zmienia tylko widok jednego okna, tak jak filtr pasm okna Cluster i rozpiętość skali, które też nie mają wpisów.

## Risks / Trade-offs

- [Spot bez emisji przechodzi przez każdy filtr, więc przy wybranym CW widać np. stacje z 14 074 kHz bez słowa „FT8”] → Zgodnie z decyzją użytkownika: lepiej pokazać spot za dużo niż ukryć stację.
- [Emisja ustalona z części pasma może być błędna i filtr ukryje taki spot] → Reguła ustalania emisji zostaje bez zmian; okno Cluster nadal pokazuje spot.
- [Polecenie czyszczenia usuwa też spoty, których przy włączonym filtrze nie widać] → Wymagane i opisane w README; spoty zostają w oknie Cluster.
- [Dopóki Edycja QSO nie używa listy, karta Emisje wpływa tylko na Band Mapę] → Opis na karcie i w README mówi, gdzie lista działa.
- [Osiem kart może nie zmieścić się w wąskim oknie Ustawień] → Rząd kart zawija się do następnego wiersza.
- [Lista zabiera ok. 26 px wysokości skali] → Przyjęte.
