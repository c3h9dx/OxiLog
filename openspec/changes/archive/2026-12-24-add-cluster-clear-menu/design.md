# Design

## Context

Motywacja: proposal.md, „Why”. Stan, który wyznacza rozwiązanie:

- `App::spots` (`SpotList`) to jedyna lista spotów. Czytają ją okna Cluster, Band Map i DX-pedition oraz skok po stacjach.
- `SpotList` nadaje spotom rosnące `id` z licznika `next_id` i trzyma granice pasm (`plan`). Duplikat rozpoznaje tylko wśród spotów, które są na liście.
- Band Mapa ukrywa wyczyszczone spoty zbiorem `bandmap_hidden`. `refresh_spot_marks` usuwa z niego i ze `spot_marks` numery spoza listy, gdy ustawione jest `spots_changed`.
- Tabela spotów rysuje tylko widoczne wiersze, według przewinięcia zapamiętanego w `App::scroll[TableId::Spots]`. Przy pustej liście zamiast tabeli jest tekst „Brak spotów.”.
- `mouse_area` nie podaje położenia kliknięcia. Menu kolumn używa z tego powodu własnego widżetu `HeaderArea`, a Band Mapa bierze położenie z płótna.

## Goals / Non-Goals

**Goals:**

- Podział ról: okno Cluster czyści źródło, Band Mapa tylko swój widok.
- To samo menu w trybie jednookienkowym i wielookienkowym.

**Non-Goals:**

- Ogólny mechanizm menu podręcznych dla wszystkich okien.

## Decisions

### D1. Usuwanie z `SpotList`

Nowa metoda `SpotList::clear()` opróżnia tylko wektor spotów. `next_id` i `plan` zostają: nowe spoty nie dostają numerów, których program już używał, a granice pasm nadal działają. Podstawienie `SpotList::default()` skasowałoby jedno i drugie.

Rozważone: osobny zbiór ukrytych spotów dla okna Cluster, jak w Band Mapie. Odrzucone, bo `sh/dx` nie przywracałoby wtedy listy, a program miałby drugi zbiór do utrzymania.

### D2. Stan zależny od listy

Obsługa polecenia, oprócz `clear()`:

- ustawia `spots_changed`, więc istniejące `refresh_spot_marks` samo opróżnia `spot_marks` i `bandmap_hidden`. Stare ukrycia są wtedy nieaktualne, a osobne czyszczenie zbioru nie jest potrzebne;
- kasuje `spot_selected` i `spot_armed`, żeby Enter nie czekał na spot, którego nie ma;
- zeruje `scroll[TableId::Spots]`. Pusta lista usuwa przewijany widżet, więc nowa tabela zaczyna od góry. Ze starym przewinięciem program rysowałby wiersze spoza widocznego miejsca;
- zamyka menu.

### D3. Menu jako warstwa nad tabelą

Menu leży w `stack!` nad tabelą spotów, z warstwą łapiącą kliknięcia i ramką `style::menu`, tak jak `with_menu` w `bandmap.rs`. Przy zamkniętym menu stos ma pustą warstwę, żeby otwarcie nie kasowało przewinięcia.

Prawy przycisk łapie widżet wokół tabeli albo tekstu „Brak spotów.”, z pominięciem nagłówka: menu dotyczy spotów, a nie kolumn. `HeaderArea` zostaje uogólniony jako `RightClickArea`: dostaje funkcję, która z położenia kursora względem widżetu buduje komunikat, a przycisk może działać na całości, tylko w pasie nagłówka albo tylko pod nim. Menu kolumn nadal potrzebuje położenia w oknie systemowym, więc funkcja dostaje także je. Drugi, prawie taki sam widżet byłby powtórzeniem ok. 100 linii.

Funkcja `menu_place` z `bandmap.rs` dostaje wysokość menu jako parametr i służy obu menu. Stan menu tabeli spotów to miejsce kliknięcia, a położenie menu wynika z bieżącego rozmiaru tabeli przy każdym rysowaniu. Menu mieści się w niej więc także wtedy, gdy tabela zmaleje, np. po rozwinięciu konsoli.

Pod otwartym menu tabela nie reaguje na mysz: warstwa pochłania kliknięcia i kółko.

### D4. Kiedy polecenie jest aktywne

Gdy `SpotList` ma choć jeden spot, także gdy filtr ukrywa wszystkie i tabela jest pusta. Polecenie usuwa całą listę, więc o aktywności nie może decydować to, co widać.

### D5. Zamykanie

- Wybór polecenia i warstwa łapiąca czyszczą stan menu.
- Esc: gałąź w `on_event` obok menu Band Mapy, w oknie, w którym jest Cluster: głównym albo jego własnym. Gdy nad oknem głównym jest okno dialogowe, Esc najpierw dotyczy jego, tak jak przy menu kolumn.
- `after_update` zamyka menu po zamknięciu okna Cluster albo logu.

### D6. Bez wpisów w Dzienniku

Lista spotów jest tymczasowa i nie jest zapisywana. Czyszczenie nie dotyczy sieci, logu ani urządzeń i nie może się nie udać. Czyszczenie Band Mapy też nie ma wpisów.

## Risks / Trade-offs

- [Czyszczenie zabiera też spoty z Band Mapy i wyróżnienia DX-pedition] → Zamierzone. Nazwa polecenia mówi o wszystkich spotach, a README opisuje skutki dla innych okien.
- [Czyszczenia nie da się cofnąć] → `sh/dx` przywraca ostatnie spoty, a aktywne stacje wracają z następnym spotem.
- [Ten sam spot przysłany po czyszczeniu przez drugi serwer wraca na listę] → Program nie pamięta usuniętych spotów. Dotyczy to spotów odebranych tuż przed czyszczeniem.
- [Uogólnienie `HeaderArea` dotyka menu kolumn] → Istniejące testy menu kolumn muszą przejść bez zmiany oczekiwań.
