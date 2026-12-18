# Design

## Context

W `crates/app/src/map.rs` metoda `MapCanvas::draw` otrzymuje aktualny motyw. Rysuje wodę, ląd i granice wewnątrz `cache.draw`, do którego przekazuje rozmiar płótna. Ponowne użycie geometrii przy tym samym rozmiarze wyjaśnia, dlaczego te warstwy mogą pokazywać stare kolory. Nakładki są rysowane oddzielnie przy każdym odrysowaniu.

## Goals / Non-Goals

Punktem odniesienia jest obecny wygląd po uruchomieniu aplikacji w danym motywie. Zakres obejmuje cykl odświeżania geometrii podkładu.

## Decisions

Przechowywać przy pamięci podręcznej mapy zestaw kolorów, z którymi wygenerowano podkład. Przed użyciem zachowanej geometrii porównać go z kolorami wody, lądu i granic wynikającymi z bieżącego motywu. Przy różnicy wyczyścić pamięć i narysować podkład z aktualnymi kolorami w tym samym odrysowaniu. Oba układy okien korzystają z tego samego widoku.

## Risks / Trade-offs

Przebudowa geometrii przy każdym odrysowaniu podnosiłaby koszt aktualizacji nakładek. Powiązanie ważności podkładu z jego kolorami pozwala ponownie używać geometrii między zmianami motywu przy stałym rozmiarze mapy.
