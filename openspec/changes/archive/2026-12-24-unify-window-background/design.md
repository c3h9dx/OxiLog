# Projekt: jednakowe tło okien w obu trybach

## Context

- Ramki w `ui.rs` używają `container::bordered_box`, którego tło to `background.weakest` z palety motywu.
- Osobne okna i New QSO w trybie wielookienkowym nie mają stylu, więc widać tło okna z motywu: `background.base`.
- Testy kontrastu w `style.rs` sprawdzają oznaczenia na `background.base`, a nie na tle ramek.

## Goals / Non-Goals

**Goals:**

- Jedno miejsce, które określa tło treści okna.

**Non-Goals:**

- Zmiana palety iced i stylu ramek.

## Decisions

### D1. Wspólny styl `style::window`

Styl ma tło `background.weakest` i jego kolor tekstu, bez obramowania i zaokrągleń. Dostaje go kontener wypełniający całe osobne okno w `window_view`, także okno dialogowe (`dialog_window_view`), i kontener New QSO w `main_view` w trybie wielookienkowym. Styl ramek bierze tło z tej samej funkcji, więc oba tryby nie rozejdą się przy późniejszej zmianie.

Alternatywy:

- Własny motyw z ciemniejszym `background.base`: zmieniłby też pola tekstowe, wodę na Mapie i wszystkie odcienie wyliczane z tła.
- Zmiana koloru okna w ustawieniach aplikacji iced: objęłaby ekran startowy i odstępy między ramkami, a jego pudełka straciłyby kontrast.

### D2. Kontrast oznaczeń

Testy kolorów w `style.rs` obejmą też `background.weakest`, z tymi samymi progami. To tło jest już używane w ramkach, więc test zabezpiecza istniejący wygląd.

## Risks / Trade-offs

- [Mniejszy kontrast pasków w tabelach, bo nieparzyste wiersze mają `background.weak`] → tak samo jest dziś w ramkach.
- [Biały błysk przy otwieraniu okna] → tło okna z motywu widać tylko do pierwszego rysowania, tak jak dziś.
