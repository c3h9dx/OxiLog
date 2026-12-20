# Projekt techniczny okna wyboru operatora

## Context

`operator_dialog()` rysuje wiersze jako przyciski `button::primary`, a wyróżnienie klawiaturą stosuje `button::success`. Niewybrane dyplomy używają `rounded(button::secondary)` i odstępu 4 px. Obecne przewijanie wyznacza granice wierszy z ich wysokości. Esc trafia do ogólnej obsługi okna, gdzie może czyścić New QSO, zatrzymać CW albo próbować zamknąć inny dialog.

## Goals / Non-Goals

**Goals**

- Korzystać z bieżącego motywu oraz zachować czytelne wyróżnienie i poprawne przewijanie.
- Wykonać wybór pustego operatora przez istniejący mechanizm sesji.

**Non-Goals**

- Zmiana kolejności operatorów, mechanizmu zatwierdzania Enterem, reguł zapisu QSO lub ustawień multi-op.

## Decisions

### Styl i geometria listy

Dla niewyróżnionych dostępnych pozycji użyć `rounded(button::secondary)`, tak jak w Dyplomach. Zachować `button::success` dla pozycji wyróżnionej klawiaturą. Przyjąć odstęp 4 px z listy Dyplomów, także przed pozycją „brak operatora”. Użyć tej samej stałej odstępu w układzie listy i obliczeniach. Początek wiersza o indeksie `i` to `i × (wysokość wiersza + odstęp)`. Wysokość treści to suma wysokości wierszy i odstępów wyłącznie między nimi. Utrzymać dotychczasowe ograniczenie wysokości widoku, aby pole nowego znaku pozostało pod listą. Kolor z motywu daje spójność również w ciemnym motywie.

### Esc i wybór sesji

Dodać gałąź Esc dla zdarzeń okna głównego, gdy dialog Operator jest otwarty. Rozpatrywać ją przed ogólną obsługą Esc także wtedy, gdy pole tekstowe miało fokus. Sprawdzić `Session::allows_no_operator()`. Jeśli metoda zwróci prawdę, użyć `Message::OpChoose(None)`, tak jak przy kliknięciu odpowiedniej pozycji. Dialog zamknie się po zaakceptowaniu wyboru w odpowiedzi sesji. Zastosować istniejącą blokadę wysłania kolejnego wyboru podczas oczekiwania. Bez prawa do pustego operatora zatrzymać obsługę Esc w obrębie dialogu. Bez otwartego dialogu nadal obowiązuje dotychczasowa obsługa klawisza.

## Risks / Trade-offs

- [Odstęp w widoku zmienia położenie wierszy] → Sprawdzić pierwszy i ostatni wiersz oraz przewijanie w obu kierunkach na długiej liście.
- [Esc ma inne działania w oknie głównym] → Przetestować Esc z fokusem w polu nowego znaku i przy gotowych danych w New QSO pod dialogiem.
