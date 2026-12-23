# Design

## Context

Motywacja: proposal.md, „Why”. Stan, który wyznacza rozwiązanie:

- `send_cw` sprawdza emisję, radio i treść dopiero przy nadawaniu i zapisuje przyczynę w `cw_error`. Z tej samej funkcji korzystają klawisze, przyciski i Enter.
- Specyfikacja rig-control wymaga pokazania przyczyny, gdy komunikat z klawisza nie został nadany.
- Karta Komunikaty ma 16 wierszy w przewijanej części Ustawień, a pola nie mają identyfikatorów. Wiersze S&P mogą być poza widokiem.
- W trybie wielookienkowym okno Ustawienia powstaje w `after_update`, więc fokus zlecony razem z otwarciem nie znajdzie jeszcze pola.

## Goals / Non-Goals

**Goals:**

- Jeden warunek aktywności przycisku, łatwy do sprawdzenia w teście.

**Non-Goals:**

- Menu podręczne przycisków.
- Zmiana działania klawiszy i Enter.

## Decisions

### D1. Warunek aktywności

Funkcja na `App` odpowiada, czy przycisk danego klawisza jest aktywny: emisja w New QSO to CW (porównanie jak w `send_cw`) i treść z bieżącego zestawu po obcięciu odstępów nie jest pusta. Etykieta nie ma znaczenia, bo nie jest nadawana.

Brak radia nie wyłącza przycisku: połączenie może wrócić w każdej chwili, a kliknięcie pokazuje przyczynę.

### D2. Prawy przycisk myszy

Każdy przycisk jest owinięty w `mouse_area` z `on_right_press`, niezależnie od treści i emisji. Przycisk iced nie przechwytuje prawego przycisku myszy, także wyłączony, więc kliknięcie do niej dociera.

### D3. Otwarcie definicji

Komunikat niesie zestaw i numer klawisza. Karta zmienia się tą samą drogą co kliknięcie w zakładkę, żeby zatwierdzić niedokończone wpisy z kart Radio i QRG. Potem Ustawienia otwierają się i wychodzą na wierzch jak z menu, a okno zminimalizowane jest przywracane.

Pola treści dostają identyfikatory z zestawu i numeru. Prośba o fokus jest zapamiętana i spełniana, gdy pole istnieje i nie zasłania go okno dialogowe, np. edytor profilu: w trybie jednookienkowym i przy otwartym już oknie od razu, a dla nowego okna systemowego po zdarzeniu `Opened`. Zamknięcie Ustawień przed spełnieniem usuwa prośbę.

Osobna operacja na widżetach przewija kartę tak, żeby pole było widoczne, według jego położenia, a nie stałej wysokości wiersza.

Rozważone: fokus po stałym opóźnieniu. Zawodzi na wolniejszym komputerze.

### D4. Bez wpisów w Dzienniku

Zmienia się tylko interfejs.

## Risks / Trade-offs

- [Operator może nie wiedzieć o prawym przycisku myszy] → Opis w README.
- [Pusty przycisk przy SSB wygląda tak samo jak wyłączony przez emisję] → Prawy przycisk myszy działa na nim przy każdej emisji.
