# Projekt: skracanie tekstu i pełna szerokość tabeli Clustera

## Context

- Komórki w `spot_table_in` to `text(...)` z domyślnym zawijaniem po słowach, w kontenerze o wysokości `ROW_H` z `clip(true)`. Druga linia powstaje i jest przycinana.
- `table.rs` (Log i Last QSO) używa `Wrapping::None`, więc tekst jest ucięty na krawędzi bez znaku.
- iced 0.14 nie ma wielokropka w tekście. Szerokość mierzy się przez `Paragraph::with_text(...).min_width()`, jak w `bandmap::text_width`.
- Kolor komórki przychodzi ze stylu kontenera (oznaczenia spotów, zaznaczenie), a nie z samego tekstu.
- `spot_table_in` zawsze odejmuje `SCROLLBAR_W` od szerokości, a obszar przewijania ma szerokość samych kolumn. Stąd pusty pas z prawej i pasek nad ostatnią kolumną. `table.rs` liczy już miejsce na pasek tylko w razie potrzeby (`needs_vertical`, `gutter`).
- Tabela rysuje tylko widoczne wiersze, ale widok powstaje od nowa przy każdej zmianie w programie.

## Goals / Non-Goals

**Goals:**

- Skracanie według rzeczywistej szerokości tekstu, także pogrubionego.
- Pomiar tylko po zmianie tekstu albo szerokości.

**Non-Goals:**

- Zmiana podstawowych szerokości kolumn i przewijania poziomego w wąskim oknie.
- Użycie widżetu w innych tabelach.

## Decisions

### D1. Własny widżet w `ellipsis.rs`

Widżet ma tekst, czcionkę i rozmiar. W `layout` bierze największą dostępną szerokość i ustala tekst do pokazania, a w `draw` rysuje akapit kolorem odziedziczonym ze stylu, jak `text`. Oznaczenia spotów działają więc bez zmian.

Stan w drzewie widżetów trzyma akapit oraz tekst, czcionkę, rozmiar i szerokość, dla których powstał. Gdy się nie zmieniły, `layout` niczego nie mierzy.

Alternatywy:

- Funkcja skracająca przy budowie widoku: mierzyłaby kilkaset komórek przy każdym odświeżeniu, a odstępy komórki trzeba by odejmować ręcznie.
- Samo `Wrapping::None`: usuwa drugą linię, ale nie pokazuje, że tekst jest ucięty.
- Limit znaków na kolumnę: czcionka jest proporcjonalna, więc wynik byłby niedokładny.

### D2. Szukanie miejsca skrócenia

Funkcja `shorten(text, width, measure)` zwraca cały tekst, gdy się mieści. W przeciwnym razie szuka połowieniem najdłuższego początku, który razem z „…” mieści się w szerokości. Tnie na granicach znaków UTF-8 i usuwa spacje przed „…”. Gdy nie mieści się nic więcej, zostaje samo „…”.

Pomiar jest parametrem, więc regułę testuje się bez czcionek. Widżet mierzy z `Wrapping::None` i takim samym kształtowaniem tekstu, z jakim rysuje.

### D3. Zastosowanie w tabeli

`cluster_view.rs` używa widżetu we wszystkich komórkach i nagłówkach. Odstępy i `clip` kontenera zostają.

### D4. Wspólne miejsce na paski

Obliczenia z `table.rs` (czy potrzebny jest pionowy pasek, szerokość dla kolumn, wysokość widocznego obszaru) przechodzą do jednej funkcji, której używają obie tabele. Uwzględnia ona, że poziomy pasek zabiera wysokość i może przez to wymusić pionowy. Tabela spotów dostaje też takie same paski: `spacing(0)`, a obszar przewijania szerszy od kolumn o miejsce na pasek.

Alternatywa: skopiowanie obliczeń do `cluster_view.rs`. Kopie rozeszłyby się tak jak teraz.

## Risks / Trade-offs

- [Pełnego tekstu nie widać bez poszerzenia okna] → dziś też go nie widać, a „…” to przynajmniej pokazuje. Dymek z pełnym tekstem może być osobną zmianą.
- [Zaokrąglenie szerokości skróci tekst, który ledwo się mieści] → test tekstu o szerokości równej kolumnie.
- [Nieaktualny akapit po zmianie treści wiersza przy przewijaniu] → porównanie całego tekstu w stanie i test zmiany tekstu przy tej samej szerokości.
