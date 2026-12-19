# Design

## Context

`spot_table_in` składa szerokości, nagłówki i komórki tabeli w tej samej kolejności. Obecnie używa `SpotMarks` do zmiany tła wiersza lub komórki. Plan `add-contests` przewiduje osobną ocenę spotu przez `ContestState` na podstawie aktywnego profilu zawodów.

## Goals / Non-Goals

Zmiana obejmuje skład kolumn i styl spotów w oknie Cluster. Źródłem statusu w trybie Standard jest istniejąca ocena DXCC i SOTA, a w trybie Contest ocena stacji i mnożnika z `add-contests`.

## Decisions

- Usunąć pozycję pasma z `WIDTHS`, nagłówków i danych tabeli. Zachować obliczanie szerokości przez `fit_widths` oraz korzystanie z `Spot.band` przy filtrowaniu i ocenie spotu.
- W trybie Standard przełożyć pola `SpotMarks.row`, `band`, `mode` i `sota` odpowiednio na kolory tekstu znaku DX, częstotliwości, emisji i SOTA. Zachować dwa stopnie oznaczenia. Gdy częstotliwość, emisja lub referencja SOTA ma oznaczenie, zastosować też pogrubienie tekstu. Dla nowego kraju pokazać jednocześnie oznaczenia kraju, rozpoznanego pasma i rozpoznanej emisji na tym paśmie. Dobierać odcienie tekstu do tła bieżącego motywu oraz zaznaczenia.
- Gdy dostępna będzie ocena `spot_mark` z `add-contests`, użyć `call_new` do stylu znaku oraz `mult` do tła wiersza. Dla zaznaczonego mnożnika pokazać zaznaczenie obrysem wiersza. Zmiany aktywnego trybu i profilu oraz aktualizacje ocen z `add-contests` muszą być widoczne na już wyświetlanych spotach.

## Risks / Trade-offs

Czerwony i pomarańczowy tekst musi dać się odczytać na zwykłym tle, paskach tabeli i tle zaznaczenia. Podczas odbioru porównać te stany w jasnym i ciemnym motywie. Część Standard można wykonać samodzielnie, a odbiór części Contest zależy od wdrożenia oceny spotów w `add-contests`.
