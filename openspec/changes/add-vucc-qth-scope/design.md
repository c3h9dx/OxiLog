# Design: zakres QTH w VUCC

## Context

`add-vucc-award` dodaje:
- kolumny `vucc_grids`, `my_vucc_grids`, `band_rx` i `freq_rx`, które wypełnia import ADIF i zapis z WSJT-X, a `vucc_grids` także LoTW;
- edycję propagacji i nazwy satelity;
- odczyt danych do VUCC z profilem i efektywnym własnym lokatorem;
- widok VUCC z wynikiem zawsze wstępnym.

Zaliczenie daje lokator z QSO, potwierdzony przez LoTW albo kartę. Lokator z karty operator wpisuje jako lokator QSO, a gdy stacja była na granicy pól, jako lokatory graniczne (`add-qso-propagation-entry`).

## Goals / Non-Goals

**Goals:**
- Wynik VUCC dla poświadczonego zakresu QTH przestaje być wstępny.

**Non-Goals:**
- Automatyczne sprawdzanie odległości z lokatorów albo współrzędnych. Środek prostokąta Maidenhead nie wystarcza do potwierdzenia limitu.
- Trwały zapis poświadczenia między uruchomieniami programu.
- Edycja danych kwalifikacji i własnych lokatorów granicznych: `add-qso-propagation-entry`.

## Decisions

### D1. Zakres QTH w widoku

Klucz pozycji to profil i efektywny własny lokator w pełnej dokładności, z nadpisaniami QSO. Gdy lokatora brak, kluczem jest efektywne `my_vucc_grids` (z QSO albo profilu), a bez obu pozycja „bez lokatora”. Lista pokazuje nazwę profilu, lokator i liczbę QSO.

Wynik i liczniki liczą się tylko z QSO wybranych pozycji. Bez wyboru obejmują wszystkie QSO, jak w `add-vucc-award`.

Poświadczenie ma dwa przełączniki: limit 200 km (50–1296 MHz i Satellite) i okrąg 300 m (od 2,3 GHz). Są aktywne tylko przy wybranej co najmniej jednej pozycji i nieaktywne, gdy wybrana jest pozycja „bez lokatora”. Kategoria traci oznaczenie „wstępny” tylko przy poświadczeniu swojego limitu.

Poświadczenie trzyma stan widoku, a nie ustawienia. Znika po zmianie zbioru wybranych pozycji i wtedy, gdy po przeliczeniu któraś wybrana pozycja przestała istnieć albo zmieniła lokator. Liczenie dla wybranego zbioru odbywa się poza pętlą rysowania, przy zmianie wyboru albo danych.

## Risks / Trade-offs

- [Poświadczenie operatora może być błędne] → Program nie sprawdza odległości. Poświadczenie jest oświadczeniem operatora, a `docs/awards.md` to opisuje.
- [Zmiana profilu zmienia lokator wielu QSO naraz] → Przeliczenie po zmianie profilu i unieważnienie poświadczenia.
