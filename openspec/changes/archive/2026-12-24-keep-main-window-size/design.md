# Projekt: stały rozmiar okna głównego przy zmianie ramek

## Context

- `sync_main_min` po każdej wiadomości liczy `Dock::min_area`: najmniejszy obszar, w którym Mapa ma swoje minimum (314 × 194 px z ramką) przy obecnych proporcjach. Ustawia go przez `window::set_min_size`.
- winit na macOS powiększa okno, gdy nowe minimum jest większe od jego rozmiaru (`set_min_inner_size`). Upuszczenie ramki dzieli cel po połowie, więc potrzebny obszar potrafi się podwoić.
- Takie zachowanie było świadomą decyzją D4 w `rework-map-window`. Ta zmiana ją zastępuje.
- Przeciąganie granicy ma własne zabezpieczenie w `Message::PaneResize` i zostaje bez zmian.
- Zmiana minimum w trakcie przeciągania krawędzi okna daje migotanie.
- Po zmianie trybu pracy okno dostaje zapisany rozmiar asynchronicznie; przez `SETTLE` flaga `settling` jest włączona, a `main_size` i `grid_size` mogą być nieaktualne.

## Goals / Non-Goals

**Goals:**

- Żadna ścieżka zmiany układu nie podaje systemowi minimum większego niż obecny rozmiar okna.
- Dopasowanie granic jako czysta funkcja drzewa, testowana bez okna.

**Non-Goals:**

- Minimum treści dla ramek innych niż Mapa.

## Decisions

### D1. `Dock::fit` przesuwa granice na drodze do Mapy

Funkcja dostaje rozmiar obszaru ramek, minimum Mapy, `FRAME_MIN` i odstęp. Idzie od korzenia do Mapy. W każdym podziale:

1. liczy minimum obu części przy dowolnych proporcjach: ramka ma swoje minimum, części wzdłuż osi się sumują z odstępem, a w poprzek liczy się większa;
2. gdy część z Mapą ma mniej niż swoje minimum, powiększa ją do niego, ale drugiej części zostawia jej minimum;
3. gdy nie wystarcza dla obu, część z Mapą dostaje resztę po minimum drugiej, nie mniej niż miała.

Podziały poza drogą do Mapy się nie zmieniają. Gdy Mapa ma swoje minimum, wynik jest identyczny z wejściem. Ponowne wywołanie niczego nie zmienia.

Alternatywy:

- Odmowa upuszczenia: przeciąganie wyglądałoby na zepsute, a przy otwieraniu z menu nie ma czego odmówić.
- Samo ograniczenie minimum okna: Mapa byłaby mała także wtedy, gdy obok jest wolne miejsce.

### D2. Moment dopasowania

Upuszczenie ramki i przebudowa stanu w `sync_panes` (otwarcie, zamknięcie, log, tryb) ustawiają flagę. Dopasowanie wykonuje się raz, gdy flaga jest ustawiona, `grid_size` jest znane i `settling` jest wyłączone. Nowe proporcje trafiają do `pane_grid` i `Dock`, więc zapisują się w ustawieniach jak po ręcznej zmianie.

Zwykła zmiana rozmiaru okna nie uruchamia dopasowania, dlatego granice nie przesuwają się same podczas przeciągania krawędzi.

### D3. Minimum okna nie większe niż okno

`sync_main_min` ogranicza wynik do `main_size` z chwili ostatniej zmiany układu, zaokrąglonego w dół. Zaokrąglenie w górę mogłoby powiększyć okno o piksel. Rozmiar jest zapamiętany, a nie bieżący, żeby minimum nie zmieniało się w trakcie przeciągania krawędzi okna.

W czasie `settling` minimum to `MAIN_MIN`, ustawione przed `window::resize`. Inaczej minimum z większego okna trybu Standard nie pozwoliłoby przywrócić mniejszego okna trybu Contest. Pełne minimum wraca po `Settled`.

### D4. Napisy na mapie

`map.rs` mierzy oba napisy przed rysowaniem i czysta funkcja decyduje, które się mieszczą: najpierw azymut z odległością, potem pogoda kosmiczna, jeśli zostaje na nią miejsce z odstępem. `draw_label` zostaje bez zmian, bo używa go też mapa VUCC.

## Risks / Trade-offs

- [Podgląd upuszczenia pokazuje połowę ramki, a Mapa dostaje więcej] → dotyczy tylko ciasnych układów; miejsce i strona podziału są takie jak w podglądzie.
- [Zapisany układ z za małą Mapą dostanie nowe proporcje po uruchomieniu] → jednorazowo i tylko wtedy, gdy obok jest wolne miejsce.
- [Oba napisy mogły dotąd nachodzić na siebie na mapie 300 × 150 px] → test sprawdza to minimum z najdłuższymi napisami; gdy się nie mieszczą, zniknie pogoda kosmiczna.
- [Windows i Linux mogą inaczej traktować nowe minimum] → minimum nigdy nie przekracza rozmiaru okna, więc wynik nie zależy od systemu.
