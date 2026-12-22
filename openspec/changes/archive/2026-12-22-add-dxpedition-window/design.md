# Design

## Context

Program ma już wszystko, czego potrzebuje nowy zbiór danych: `online::Dataset` z odstępem, ponawianiem, kopią w `cache/<id>.json` i wpisami w Dzienniku oraz `App::online_feeds`, które przy wyłączonym ustawieniu `internet` nie zwraca żadnego zbioru. Okna robocze wynikają z `WindowKind::MENU`; z tej listy budują się oba menu. Spoty są w `App::spots` (do 1000, z 60 minut, razem z dekodami WSJT-X).

Kanał `https://www.ng3k.com/adxo.xml` sprawdzony 2026-12-22 (62 wpisy, 22 KB):

- Tytuł ma stały układ: `<podmiot>: <daty> -- <znak> -- QSL via: <trasa>`. Osobnych pól z datami nie ma.
- Daty mają trzy postaci: `Jan 9-17, 2027`, `Nov 8-Dec 29, 2026`, `Nov 26, 2026-Jan 6, 2027`. Dały się odczytać we wszystkich 62 wpisach.
- W 21 wpisach zamiast znaku jest prefiks (`EA8`). Reguły z D3 dały pełny znak w 20 z nich; jedyny brak to 4S6 („as TBA”).
- W zakresie 60 dni mieszczą się 43 wpisy, z czego 12 trwa (jeden z trwających, 4S6, bez znaku).

## Goals / Non-Goals

**Goals:**
- Odczyt kanału, wybór wierszy i dopasowanie znaków jako czyste funkcje z podanym dniem, testowane bez sieci i okna.
- Jedna definicja „znaku ekspedycji” dla tabeli i dla dopasowania spotów.

**Non-Goals:**
- Numer DXCC ekspedycji i porównanie z logiem.
- Warunkowe pobieranie (`ETag`): 22 KB raz na dobę tego nie wymaga.
- Klikanie wiersza (strona QRZ, wpis do New QSO).

## Decisions

### D1. Źródło: RSS ADXO

RSS jest przeznaczony dla programów i ma wszystkie potrzebne dane. Alternatywy:
- tabela HTML ADXO: ma osobne kolumny dat, ale jej odczyt psuje każda zmiana wyglądu strony;
- `dxcal.ics` (KK7DS, podany na stronie ADXO): najprostsze daty, ale to przetworzone dane ADXO na innym serwerze i bez linku, z którego czytamy część znaków.

### D2. Zbiór `adxo`

Moduł `crates/app/src/dxpedition.rs` z `Dataset<Vec<Expedition>>`: `id` `adxo`, `log_name` `DXpeditions (ADXO)`, odstęp 24 h, opis `<N> entries`. Pobranie przez `stream_with` i `online::get_limited` z limitem 1 MB. Kopię przy starcie wczytuje `load_logged`, a `App::online_feeds` dostaje `"adxo"`.

`Expedition` ma `entity`, `calls: Vec<String>`, `start` i `end` jako `RRRR-MM-DD`. Taki zapis porównuje się jak tekst, więc zakres i kolejność nie wymagają arytmetyki dat poza „dziś + 60 dni” (`time::format_utc`). Program trzyma w stanie `Option<Vec<Expedition>>`; `None` oznacza brak pobranej listy.

Kanał jest dzielony na elementy `<item>`, a każdy czyta osobno `quick_xml::de` (jak callbooki), z polami `title`, `link` i `description`. Dzięki temu błąd XML w jednym ręcznie pisanym wpisie pomija tylko ten wpis. Wpis bez podmiotu, z datą spoza trzech postaci, z datą niemożliwą albo z końcem przed początkiem jest pomijany. Pojedynczy dzień (`Jan 5, 2027`) też jest przyjmowany, choć w próbce go nie było. `parse` dodaje wpis WARN o pominiętych; robi to tylko przy pobraniu, więc wpis nie powtarza się przy wczytaniu kopii.

### D3. Znaki ekspedycji

Pełny znak ma co najmniej jedną część z cyfrą i literą na końcu (`5H1RK`, `V47YA`); `EA8`, `S79` i `JD1` to prefiksy. Kandydaci w tej kolejności, bez powtórzeń:

1. znak z tytułu, jeśli jest pełny;
2. parametr `aliasFrom` z linku do QRZ, np. `aliasFrom=EA8/M9WHU`;
3. gdy w tytule jest prefiks: słowa opisu, które mają go jako część znaku łamanego (`J6/KB4YKC`, `JJ0XMT/JD1`) albo się od niego zaczynają (`T88RU` dla `T8`);
4. znak po słowach `also using` w opisie (`5X1Q`, `FY/F4GPK`).

Słowo po `@` jest pomijane: `@J68HZ` to stacja goszcząca. Znak domowy (`By M9WHU`) i menedżer QSL nie spełniają żadnej z reguł, gdy ich znak nie zaczyna się od prefiksu ekspedycji.

Alternatywa: każdy znak z opisu. Odrzucona, bo spot domowego znaku operatora wyróżniałby ekspedycję.

### D4. Podmiot z ADXO bez poprawiania

Tabela pokazuje nazwę z kanału. W próbce jedna była błędna: JD1/JI1IZS z Chichijimy jako „Palau”. Ustalanie kraju ze znaku nie jest pewniejsze: `JD1` obejmuje Ogasawarę i Minami Torishimę, a część wpisów nie ma pełnego znaku. Gdy dojdzie porównanie z logiem, numer DXCC trzeba będzie ustalić osobno.

### D5. Dopasowanie spotów

`call_key(znak)`: wielkie litery, podział na `/`, bez części `P`, `M` i `QRP`, pozostałe części posortowane. Znak spotu pasuje, gdy klucze są równe. Przy rysowaniu okno buduje zbiór kluczy ze wszystkich spotów z `App::spots`, bez filtrów Clustera, i wyznacza wyróżnione wiersze. Dla 1000 spotów i kilkudziesięciu wierszy to mała praca i nie wymaga unieważniania stanu; wygasanie spotów działa samo.

Gdy klucz pasuje do kilku wierszy, wyróżniony jest pierwszy na liście. Przy kolejności po dacie rozpoczęcia trwające są zawsze przed nadchodzącymi, więc to daje trwający, a bez niego najbliższy.

Alternatywa: osobna pamięć „znak słyszany dziś”. Odrzucona: wyróżnienie ma mówić, że ekspedycja jest teraz na pasmach.

### D6. Okno

`WindowKind::Dxpeditions` w `MENU` po DXCC, rozmiar domyślny 520 × 420, w trybie jednookienkowym ramka z boku jak DXCC. Jak Cluster wymaga otwartego logu i należy do układu trybu pracy. Tytuł „DX-pedition” w obu plikach tłumaczeń.

Tabela korzysta z `table::fit_widths` i `ROW_H`. Oznaczenia:

| Stan | Wygląd |
|---|---|
| trwa | tło wiersza `primary.weak` |
| znak w spotach, także przed rozpoczęciem | tło wiersza `success.weak` zamiast tła trwającej, znak pogrubiony z symbolem `●` |

Czerwony i pomarańczowy oznaczają w programie nowości DXCC, więc tu nie są używane. Pod tabelą nie ma nic: ani legendy, ani źródła, ani czasu pobrania (decyzja użytkownika). Znaczenie oznaczeń i źródło opisuje `README.md`, a czas pobrania jest we wpisach Dziennika.

Przy otwartym oknie subskrypcja co 60 s przerysowuje je po zmianie dnia UTC, tą samą subskrypcją co Mapę (`RedrawTick`).

### D7. Trwające bez znaku

Po próbie okna użytkownik zdecydował, że trwająca ekspedycja bez znanego znaku nie jest pokazywana: nie da się jej rozpoznać na paśmie ani wyróżnić ze spotem. Nadchodząca bez znaku zostaje na liście, bo znak bywa podawany później. Filtr działa przy wyborze wierszy, a nie przy odczycie kanału, więc kopia zawiera wszystkie wpisy.

## Risks / Trade-offs

- [ADXO zmieni układ tytułów] → wpisy są pomijane z WARN, a gdy żadnego nie da się odczytać, zostaje poprzednia kopia. Okno nie pokazuje, że lista się starzeje; widać to tylko w Dzienniku.
- [Kanał nie podaje zasad użycia, tylko notkę copyright] → jedno zapytanie na dobę z `User-Agent` programu, źródło podane w `README.md`. Każda kopia programu pobiera dane sama; OxiLog ich nie rozsyła.
- [Reguły znaków pominą nietypowy zapis] → wiersz ma pusty znak albo nie jest wyróżniany; reszta działa. Próbka kanału w testach pilnuje obecnych przypadków.
- [Znak rezydenta zgodny ze znakiem ekspedycji przed jej początkiem] → wiersz jest wyróżniony wcześniej; że termin jeszcze nie nadszedł, widać po datach.
- [Długo trwające wpisy, np. HP1EU do końca 2027] → zawsze są na górze listy. Wynika to z kolejności po dacie rozpoczęcia.
