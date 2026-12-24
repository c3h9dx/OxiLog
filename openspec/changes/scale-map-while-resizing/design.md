# Projekt: skalowanie Mapy przy zmianie rozmiaru

## Context

- `MapCanvas` to program `canvas` z iced. Podkład (`draw_world`) trzyma w `canvas::Cache`, a noc, trasy, znaczniki i napisy rysuje za każdym razem.
- `Cache` zwraca gotowy rysunek tylko dla tych samych wymiarów płótna. Zmiana o piksel oznacza przeliczenie wszystkich trójkątów i linii na procesorze.
- `Program::draw` zwraca geometrię i nie może ustawić przekształcenia. Moduł rysujący iced umie narysować zapamiętaną geometrię z przesunięciem i jednakową skalą (`with_transformation`), w wgpu i w tiny-skia.
- Mapa ma zawsze proporcje 2:1 (`fit_2_to_1`), więc jednakowa skala wystarcza.
- `draw_world` używa też mapa VUCC z własną pamięcią podręczną.

## Goals / Non-Goals

**Goals:**

- Zmiana rozmiaru nie wywołuje `draw_world` przy każdym kroku.

**Non-Goals:**

- Przyspieszenie samego `draw_world` i pierwszego rysowania.

## Decisions

### D1. Podkład jako osobny widżet

Nowy widżet zajmuje cały obszar Mapy, liczy prostokąt przez `fit_2_to_1` i rysuje podkład przez `with_transformation`: przesunięcie do rogu mapy i skala `obecna szerokość / szerokość odniesienia`. Podkład powstaje w układzie od zera, w rozmiarze odniesienia, bez pustych pasów wokół mapy. Zmiana samych pasów niczego więc nie przelicza.

`canvas` z nakładkami leży nad nim w `stack` i korzysta z tego samego `fit_2_to_1`, dlatego znaczniki trafiają w te same miejsca.

Alternatywy:

- Rysowanie lądów wprost z gotowych trójkątów: usuwa część pracy, ale granice nadal są liczone przy każdym kroku.
- Obraz (tekstura) podkładu: rozmywa się przy powiększaniu i wymaga rysowania poza ekranem.

### D2. Szerokość odniesienia

Stan w drzewie widżetów trzyma szerokość odniesienia, ostatnią szerokość i czas jej zmiany. Przy `RedrawRequested`:

- pierwsza szerokość od razu staje się odniesieniem,
- po zmianie widżet prosi o odrysowanie za 150 ms (`request_redraw_at`),
- gdy od ostatniej zmiany minęło 150 ms, obecna szerokość staje się odniesieniem i podkład powstaje na nowo.

Gdy skala wyjdzie poza zakres od 0,5 do 2, odniesienie zmienia się od razu, żeby granice nie były wyraźnie za grube albo za cienkie.

### D3. Pamięć podręczna i motyw

`MapCache` zostaje w `App`, więc podkład przeżywa przebudowę widoku. Kluczem są kolory i rozmiar odniesienia. Zmiana kolorów czyści ją jak dotąd, także w trakcie zmiany rozmiaru.

## Risks / Trade-offs

- [Grubość granic zmienia się w trakcie przeciągania] → najwyżej dwukrotnie i tylko do 150 ms po ostatniej zmianie.
- [Podkład i nakładki rozjadą się o ułamek piksela] → wspólny `fit_2_to_1` i test położenia znacznika przy skali różnej od 1.
- [Zatrzymanie przeciągania bez puszczenia krawędzi wywoła dokładne rysowanie] → jedno przeliczenie, tyle co dziś przy każdym kroku.
- [`keep-main-window-size` też zmienia `map.rs`] → tamta zmiana dotyczy napisów w `canvas`, a ta podkładu; kolejność wdrożenia jest dowolna.
