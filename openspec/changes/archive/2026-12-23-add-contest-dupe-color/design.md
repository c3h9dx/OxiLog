# Design

## Context

- `State::spot_mark` (`contest/state.rs`) zwraca `SpotMark { points, multiplier }`. Dla duplikatu zwraca wartość domyślną, taką samą jak dla stacji w niedozwolonej emisji.
- Skok po stacjach (`jump_spot`) sam wywołuje `is_dupe` ze znakiem, pasmem i emisją spotu.
- `cluster_spot_marks` łączy oznaczenia obu trybów w parę `(SpotMarks, bool)`, a `map_mark` przekazuje ją Band Mapie.
- Podpisy Band Mapy starsze niż 15 minut mają krycie 0,4 i cieńszą czcionkę. Podpis bez oznaczeń wygląda wtedy na szary.

## Goals / Non-Goals

**Goals:**
- Duplikat widoczny od razu i nie do pomylenia ze starym spotem.
- Jedna reguła duplikatu dla kolorów i skoku.

**Non-Goals:**
- Oznaczenie stacji z logu w trybie Standard.
- Ukrywanie duplikatów i zmiana działania skoku.
- Zmiana wyglądu starych spotów.

## Decisions

### D1. Duplikat jako pole `SpotMark`

`SpotMark` dostaje pole `dupe`, liczone przez `is_dupe` z tymi samymi argumentami co w skoku. `points` i `multiplier` duplikatu są zawsze `false`. Duplikat ma pierwszeństwo przed sprawdzeniem dozwolonych emisji i punktów, bo QSO jest już w logu niezależnie od tego, ile dało punktów.

Alternatywa: osobne wywołanie `is_dupe` w widokach. Odrzucona, bo reguła byłaby w trzech miejscach.

### D2. Osobna informacja, nie nowy `Mark`

`Mark` opisuje nowości DXCC, ma kolejność ważności i trafia do kilku komórek tabeli. Duplikat nie jest nowością i istnieje tylko w zawodach. `cluster_spot_marks` zwraca więc małą strukturę z oznaczeniami nowości, mnożnikiem i duplikatem zamiast pary. Band Mapa i Cluster czytają z niej to samo.

### D3. Szary i „✓” na Band Mapie

Sam szary byłby nie do odróżnienia od starego podpisu bez oznaczeń. „✓” za znakiem działa także przy starym i zaznaczonym spocie, gdzie kolor jest inny. Kolejność kolorów zostaje: zaznaczenie, potem wygaszenie starego spotu, potem oznaczenie.

„✓” jest częścią tekstu podpisu. Program rysuje już ten znak w menu na Windows i Linuksie, a płótno używa zastępczej czcionki dla znaków spoza ASCII. Duplikat nie ma ramki, więc szerokość ramki się nie zmienia.

Alternatywy: przekreślenie znaku utrudnia czytanie; kursywa jest za mało widoczna.

### D4. Bez „✓” w Clusterze

Tabela nie wygasza starych spotów, więc szary jest tam jednoznaczny, a dopisek w kolumnie DX wyglądałby jak część znaku.

### D5. Odcień

Szary jest w `style.rs`, osobny dla jasnego i ciemnego wyglądu. Ma kontrast co najmniej 3:1 z tłem okna oraz z wierszem zwykłym, naprzemiennym i zaznaczonym. Musi też wyraźnie różnić się od zwykłego koloru tekstu.

## Risks / Trade-offs

- [Stary duplikat w ciemnym wyglądzie jest słabo widoczny, tak jak dziś inne stare spoty] → To stacja, której operator nie potrzebuje; „✓” zostaje. Czytelność starych spotów to osobny temat.
- [„✓” wydłuża podpis w wąskim oknie] → Dwa znaki; podpisy są po prawej stronie osi i mają zapas miejsca.
- [Wymagania z `add-band-segments` nie są jeszcze w głównych specyfikacjach] → Najpierw archiwizacja `add-band-segments`, potem tej zmiany.
