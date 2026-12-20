# Design: lokatory z karty i zakres QTH w VUCC

## Context

`add-vucc-award` dodaje:
- tabelę `qso_grid_confirmation` z wierszami `LOTW` i `CARD` oraz kolumną `needs_review`;
- zbiorczy odczyt QSO do VUCC z profilem i efektywnym lokatorem własnym;
- stan VUCC w oknie Dyplomy z wynikiem zawsze wstępnym.

Wiersze `CARD` i `needs_review` są tam tylko czytane. Pola kwalifikacji (`PROP_MODE`, `BAND_RX`, `VUCC_GRIDS`, `APP_OXILOG_AIRBORNE`, `APP_OXILOG_LASER`) mają własne kolumny w `qso` (`prop_mode`, `band_rx`, `vucc_grids`, `app_oxilog_airborne`, `app_oxilog_laser`), ale wypełnia je tylko import ADIF.

## Goals / Non-Goals

**Goals:**
- Operator zapisuje lokator ze sprawdzonej karty i dane kwalifikacji QSO bez opuszczania Edycji QSO.
- Wynik VUCC dla poświadczonego zakresu QTH przestaje być wstępny.

**Non-Goals:**
- Automatyczne sprawdzanie odległości z lokatorów albo współrzędnych. Szeroki lokator ani środek prostokąta Maidenhead nie wystarczają do potwierdzenia limitu.
- Trwały zapis poświadczenia między uruchomieniami programu.

## Decisions

### Edycja pól kwalifikacji w kolumnach `qso`
`QsoEdit` dostaje pola kwalifikacji VUCC i zapisuje je w kolumnach z `add-vucc-award`. Puste pole zapisuje NULL. Walidacja listy granicznej, `PROP_MODE` i pasma odbioru używa tych samych reguł co import z `add-vucc-award`.

Gdy QSO ma w `adif_extra` niepoprawną wartość jednego z tych pól (np. z importu), poprawny zapis z Edycji QSO usuwa ją z `adif_extra`, żeby eksport nie zawierał tego pola dwa razy. Poza tym `adif_extra` zostaje nietknięte.

Alternatywa: przepisywanie tych pól w `adif_extra`. Odrzucona, bo program nie trzyma w `adif_extra` pól, które obsługuje, a pola dodatkowe z założenia nie są edytowalne (`qso-logging`).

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

- [Niepoprawna wartość z importu w `adif_extra` i poprawna w kolumnie dałyby dwa takie same pola w eksporcie] → Zapis edycji usuwa z `adif_extra` tylko to jedno pole, a pozostałe tagi zostają bez zmian. Test sprawdza oba przypadki.
- [Poświadczenie operatora może być błędne] → Program nie sprawdza odległości. Poświadczenie jest jawnym oświadczeniem operatora, a `docs/awards.md` to opisuje.
- [Zmiana profilu zmienia lokator wielu QSO naraz] → Przeliczenie stanu po zmianie profilu i unieważnienie poświadczenia, gdy zmieniła się wartość wybranej pozycji.
