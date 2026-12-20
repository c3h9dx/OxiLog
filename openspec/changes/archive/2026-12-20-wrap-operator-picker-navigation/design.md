# Projekt zawijania nawigacji w oknie Operator

## Context

`OpenLog::move_operator_highlight(down)` w `state.rs` wylicza nowy indeks na bieżącej liście `operator_options()`. Obecnie ogranicza go do krańców: `(index + 1).min(last)` w dół i `saturating_sub(1)` w górę. Zwraca indeks, który `app.rs` przekazuje do `ui::reveal_operator`. Ta funkcja przewija listę tylko wtedy, gdy wiersz jest poza widokiem, i ustawia górną albo dolną krawędź wiersza.

## Goals / Non-Goals

**Goals**

- Zawijanie w obu kierunkach na tej samej liście co widok, także z pozycją „brak operatora”.

**Non-Goals**

- Zmiana pierwszego ruchu bez wyróżnienia, zatwierdzania, Esc, stylu i geometrii listy.

## Decisions

### Arytmetyka modulo w `move_operator_highlight`

Przy istniejącym wyróżnieniu nowy indeks to `(index + 1) % len` w dół i `(index + len - 1) % len` w górę. Lista z jedną pozycją pozostaje na tej pozycji. Gałąź bez wyróżnienia i pusta lista się nie zmieniają. Przewijanie nie wymaga zmian: przy przeskoku z ostatniej na pierwszą pozycję `operator_scroll_target` zwraca górną krawędź pierwszego wiersza (0), a przy przeskoku w drugą stronę dolną krawędź ostatniego wiersza przy dolnej krawędzi widoku.

## Risks / Trade-offs

- [Przytrzymanie skrótu wielokrotnie obiega listę] → Akceptowalne i zgodne z typową nawigacją list; wyróżnienie nie zatwierdza wyboru.
