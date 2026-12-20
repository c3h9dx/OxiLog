# Design: lokatory z karty i zakres QTH w VUCC

## Context

`add-vucc-award` dodaje:
- tabelę `qso_grid_confirmation` z wierszami `LOTW` i `CARD` oraz kolumną `needs_review`;
- zbiorczy odczyt QSO do VUCC z profilem i efektywnym lokatorem własnym;
- stan VUCC w oknie Dyplomy z wynikiem zawsze wstępnym.

Wiersze `CARD` i `needs_review` są tam tylko czytane. Pola kwalifikacji (`PROP_MODE`, `BAND_RX`, `VUCC_GRIDS`, `APP_HLOG_AIRBORNE`, `APP_HLOG_LASER`) przychodzą wyłącznie z importu ADIF i siedzą w `adif_extra`, którego dziś program nie edytuje.

## Goals / Non-Goals

**Goals:**
- Operator zapisuje lokator ze sprawdzonej karty i dane kwalifikacji QSO bez opuszczania Edycji QSO.
- Wynik VUCC dla poświadczonego zakresu QTH przestaje być wstępny.

**Non-Goals:**
- Automatyczne sprawdzanie odległości z lokatorów albo współrzędnych. Szeroki lokator ani środek prostokąta Maidenhead nie wystarczają do potwierdzenia limitu.
- Trwały zapis poświadczenia między uruchomieniami programu.

## Decisions

### Edycja pól kwalifikacji w `adif_extra`
`QsoEdit` dostaje pola kwalifikacji VUCC. Zapis edycji przepisuje w `adif_extra` tylko te pięć pól: ustawia je albo usuwa, gdy są puste, i zachowuje pozostałe pola w ich kolejności. Walidacja listy granicznej używa parsera z `add-vucc-award`.

Alternatywa: osobne kolumny w `qso`. Odrzucona, bo wymagałaby migracji i przenoszenia danych z `adif_extra`, a import i eksport już obsługują te pola jako dodatkowe.

### Lokator z karty w transakcji edycji
Zapis Edycji QSO w jednej transakcji:
- zapisuje albo usuwa wiersz `CARD` w `qso_grid_confirmation`;
- usuwa wiersz `CARD`, gdy karta nie jest otrzymana;
- przy zmianie znaku, czasu albo pasma ustawia `needs_review = 1` w pozostałych wierszach QSO.

Zapis lokatora z karty zeruje `needs_review` wiersza `CARD`. Import LoTW zastępujący lokatory zeruje `needs_review` wiersza `LOTW`. Pole lokatora z karty w formularzu jest aktywne tylko przy zaznaczonej karcie.

### Zakres QTH w widoku
Klucz pozycji to profil i znormalizowany efektywny lokator własny, w pełnej dokładności, z nadpisaniami QSO. Lista pozycji pokazuje nazwę profilu, lokator i liczbę QSO. Operator zaznacza jedną albo kilka pozycji. Wynik i liczniki liczą się tylko z QSO wybranych pozycji. Bez wyboru wynik obejmuje wszystkie QSO, jak w `add-vucc-award`.

Poświadczenie ma dwa przełączniki: limit 200 km (50–1296 MHz i Satellite) i okrąg 300 m (od 2,3 GHz). Kategoria jest pokazana bez oznaczenia „wstępny” tylko przy poświadczeniu odpowiedniego limitu.

Poświadczenie trzyma stan widoku, a nie ustawienia. Znika po zmianie zbioru wybranych pozycji i po przeliczeniu stanu, w którym zmieniła się wartość którejkolwiek wybranej pozycji. Liczenie dla wybranego zbioru odbywa się poza pętlą renderowania, przy zmianie wyboru albo danych.

## Risks / Trade-offs

- [Edycja nadpisuje pola dodane w `adif_extra` przez inny program] → Edycja zmienia tylko pięć pól kwalifikacji, a pozostałe zostają bez zmian. Test sprawdza zachowanie innych tagów.
- [Poświadczenie operatora może być błędne] → Program nie sprawdza odległości. Poświadczenie jest jawnym oświadczeniem operatora, a `docs/awards.md` to opisuje.
- [Zmiana profilu zmienia lokator wielu QSO naraz] → Przeliczenie stanu po zmianie profilu i unieważnienie poświadczenia, gdy zmieniła się wartość wybranej pozycji.
