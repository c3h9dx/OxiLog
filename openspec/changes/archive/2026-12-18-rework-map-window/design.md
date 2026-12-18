# Design

## Context

- `map.rs`: `map_window` składa kolumnę z płótna (`MapCanvas`) i trzech wierszy tekstu (`map-me`/`map-me-unknown`, `map-dx`/`map-dx-none`, `map-path`). `fit_2_to_1` daje największy prostokąt 2:1 wyśrodkowany w poziomie i przyklejony do górnej krawędzi.
- Ramki trybu jednookienkowego to `pane_grid` z jednym wspólnym minimum `FRAME_MIN` dla wszystkich ramek; okna systemowe mają stałe `min_size`.
- Ląd i obrysy są w pamięci podręcznej płótna (klucz: rozmiar), noc i znaczniki rysowane przy każdym rysowaniu.
- Pozycje liczy `map_window`: własna z `geo::station_position` aktywnego profilu, korespondent z `geo::grid_center(entry.grid)`. New QSO nie zna dziś azymutu.
- Planowane zmiany dotykają tych samych miejsc: `add-space-weather` (K i SFI), `add-dxcc` (pozycja korespondenta z kraju DXCC).
- Specyfikacje: `specs/map-view`, `specs/qso-entry`.

## Goals / Non-Goals

**Goals:**
- Jedno źródło pozycji (własnej i korespondenta) dla Mapy i New QSO, żeby `add-dxcc` zmieniło je w jednym miejscu.
- Napis na mapie rysowany na płótnie, bez dodatkowych widżetów wokół mapy, zawsze czytelny dzięki minimalnemu rozmiarowi Mapy.

**Non-Goals:**
- Przybliżanie, przesuwanie, inne środki mapy.
- Odległość w New QSO.

## Decisions

### D1. Dopasowanie mapy: prostokąt 2:1 wyśrodkowany w obu osiach

`fit_2_to_1` liczy `w = min(width, 2·height)`, `h = w/2` i wyśrodkowuje prostokąt w pionie i poziomie (dziś tylko w poziomie, bo pod mapą były wiersze tekstu). Płótno wypełnia cały obszar ramki albo okna, bez wewnętrznego odstępu poza dotychczasowym marginesem ramki. Puste pasy mają kolor tła okna, jak dziś.

### D2. Napis na mapie

- Rysowany na płótnie w warstwie znaczników (bez pamięci podręcznej), w lewym dolnym rogu prostokąta mapy, z odstępem 6 px: tekst „300° · 471 km” na półprzezroczystym prostokącie w kolorze tła, w kolorze tekstu motywu.
- Napis jest zawsze, gdy znane są obie pozycje; jego miejsce zapewnia minimalny rozmiar mapy (D4).
- Ten sam róg posłuży indeksowi K i SFI (`add-space-weather`, osobny wiersz napisu nad azymutem) i oznaczeniu pozycji przybliżonej (`add-dxcc`, znak „≈” przed azymutem).
- Tekst napisu z tłumaczenia (`map-path`, zmieniony na wersję krótką); usunięte klucze `map-me`, `map-me-unknown`, `map-dx`, `map-dx-none`.

### D3. Wspólne pozycje dla Mapy i New QSO

Funkcja `positions(app) -> (Option<LatLon>, Option<LatLon>)` w `map.rs` (albo w module stanu), używana przez płótno Mapy i przez widok New QSO. New QSO pokazuje `Az 300°` jako etykietę za polem lokatora korespondenta (`geo::bearing_distance`, tylko azymut, zaokrąglony do pełnych stopni). Liczenie przy rysowaniu wystarcza, bo to jedno działanie trygonometryczne.

### D4. Minimalny rozmiar Mapy

- Stała `MAP_MIN = 300 × 150 px` w `map.rs`: najmniejsza mapa, na której mieści się napis.
- Tryb wielookienkowy: okno systemowe Mapy ma `min_size` równe `MAP_MIN` powiększonemu o margines okna (8 px z każdej strony), nie mniej niż dotychczasowe minimum okien.
- Tryb jednookienkowy: `pane_grid` nie ma minimum dla jednej ramki, więc:
  - minimalna ramka Mapy to `MAP_MIN` powiększone o margines zawartości i pasek tytułu;
  - `Dock` liczy z drzewa podziałów i ich proporcji najmniejszy obszar ramek, w którym ramka Mapy ma swoje minimum (inne ramki pilnuje `FRAME_MIN`);
  - przeciągnięcie podziału, po którym ten obszar przekroczyłby obecny obszar ramek, jest odrzucane (proporcja zostaje);
  - okno główne dostaje minimum (`window::set_min_size`): ten obszar plus otoczenie ramek: margines obszaru ramek i wysokości paska menu (gdy jest w oknie) i paska stanu, mierzone `sensor`. Otoczenie liczone jest z wielkości niezależnych od rozmiaru okna, więc minimum zmienia się tylko przy zmianie układu ramek, nigdy w trakcie przeciągania krawędzi okna (zmiana minimum w tym czasie daje migotanie). Nie mniej niż dotychczasowe minimum i nie więcej niż ekran;
  - gdy ramka Mapy trafi w za małe miejsce (otwarcie, przeniesienie), okno główne powiększa się do nowego minimum.

### D5. Long path

- `hlog_core::geo::long_path(from, to, segments)`: punkty koła wielkiego od `from` do `to` w kierunku przeciwnym do krótkiej drogi (kąt 2π − d); dla punktów pokrywających się albo antypodycznych brak linii.
- Rysowana w warstwie znaczników, pod linią short path, kolorem `primary` motywu (niebieskim, jak znacznik własnej stacji), tym samym podziałem na południku 180° co short path. Bez napisu: azymut i odległość w napisie dotyczą krótkiej drogi.

## Risks / Trade-offs

- [Znika informacja, że pozycja stacji jest nieznana] → Brak znacznika i brak azymutu w New QSO wystarczą jako sygnał; użytkownik o to prosił.
- [Okno główne w trybie jednookienkowym może się powiększyć po wstawieniu Mapy w ciasne miejsce] → Minimum ograniczone rozmiarem ekranu; użytkownik może przestawić ramki.
- [Napis może zasłonić znacznik w lewym dolnym rogu (np. Ameryka Południowa)] → Mały napis z półprzezroczystym tłem; znacznik nadal widoczny pod spodem.

## Open Questions

Brak.
