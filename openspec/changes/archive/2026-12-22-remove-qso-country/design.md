# Design

## Context

Użycie `country` w kodzie (sprawdzone 2026-12-22):

| Miejsce | Co robi z `country` |
|---|---|
| `store.rs`, `logbook.rs`, `model.rs` (`DxccFields`) | zapis i odczyt; wartość pochodzi z `DxccInfo::name` przy zapisie, z „Przelicz DXCC” albo z importu |
| `adif/map.rs` | import i eksport `COUNTRY` |
| Edycja QSO (`ui.rs`, `state.rs` `DxccForm`, `app.rs` `EditField::Country`) | pole tekstowe |
| dyplomy, okno DXCC, zawody, Cluster, mapa | nie używa; nazwy biorą z listy krajów |
| Club Log, eQSL, LoTW | nie wysyła |

Kolumnę dodaje `0004_dxcc_qsl.sql`, a widok `qso_effective` wymienia ją w plikach `0004`–`0008`. Lista krajów (`CtyList`) ma tylko kraje aktualne. Dyplomy nie liczą numerów spoza listy.

## Goals / Non-Goals

**Goals:**
- Jedno źródło nazwy kraju: lista krajów i numer DXCC.
- Numer DXCC kraju skreślonego przechodzi bez zmian przez zapis, edycję, import i eksport.

**Non-Goals:**
- Lista krajów skreślonych z nazwami.
- `COUNTRY_INTL`, `MY_COUNTRY` i `MY_COUNTRY_INTL`: program ich nie obsługuje, więc zostają w polach dodatkowych.
- Kontynent i strefy: zostają w QSO, bo różnią się między znakami jednego kraju (np. USA) i podlegają ręcznej poprawce.

## Decisions

### D1. Usunięcie kolumny w istniejących plikach SQL

`ALTER TABLE qso ADD COLUMN country` znika z `0004_dxcc_qsl.sql`, a `q.country` z widoku w `0004`–`0008`. `DxccFields` traci pole `country`, więc kompilator wskaże wszystkie użycia. Wersja schematu się nie zmienia.

Log utworzony wcześniej ma nadal kolumnę `country`. Zapytania jej nie wymieniają, a dopuszcza ona NULL, więc taki log powinien się otwierać; stara wartość jest wtedy martwa. Nie jest to jednak obsługiwany przypadek i nie dostaje testu.

### D2. Nazwa po numerze: `CtyList::name(dxcc)`

Nowa funkcja szuka wprost w `entities` i zwraca nazwę kraju. Istniejące `entity(dxcc)` się nie nadaje: ustala kraj przez wyszukanie prefiksu głównego i zwraca `None` dla krajów, których prefiks nie jest zwykłym prefiksem (np. `3Y/b`, `CE9`). Edycja QSO uznałaby wtedy Bouvet za kraj spoza listy.

### D3. Edycja QSO

Wiersz „Nazwa kraju” znika, a w wierszu numeru DXCC obok pola pojawia się tekst wyliczany przy rysowaniu z wpisanej wartości i `dxcc_list()`:

| Numer | Lista krajów | Tekst |
|---|---|---|
| na liście | wczytana | nazwa kraju |
| poprawna liczba 1–999 spoza listy | wczytana | „nie ma na liście krajów” |
| pusty albo niepoprawny | dowolna | brak |
| dowolny | brak listy | brak |

Tekst wylicza czysta funkcja, testowana bez okna. Numer spoza listy nie blokuje zapisu, tak jak dziś.

Alternatywa: usunąć nazwę z Edycji QSO całkiem. Odrzucona, bo sam numer nie mówi użytkownikowi, jaki kraj wpisał.

### D4. `COUNTRY` w imporcie jest pomijane, a nie zachowywane w `adif_extra`

`to_qso` pomija `COUNTRY` przed sprawdzeniem powtórzonych pól, bo inaczej drugie wystąpienie trafiłoby do pól dodatkowych. Zwykła droga pola nieobsługiwanego (`adif_extra`) nie pasuje: pole wróciłoby w eksporcie i w raporcie importu, a nazwa byłaby drugim, niezależnym od numeru źródłem kraju.

Rekord z `COUNTRY` bez `DXCC` zostaje bez kraju, jak dziś; uzupełnia go polecenie przeliczenia DXCC. Zapis z WSJT-X używa tej samej funkcji, a bez `DXCC` ustala kraj ze znaku.

## Risks / Trade-offs

- [Nazwa kraju z cudzego pliku ADIF przepada] → kraj niesie numer `DXCC`; plik źródłowy pozostaje bez zmian. Decyzja użytkownika.
- [Program odbierający eksport czyta tylko `COUNTRY`] → taki program musi ustalić kraj z `DXCC`, które jest standardowym polem ADIF, albo ze znaku. Decyzja użytkownika.
- [Nazwa w Edycji QSO może się zmienić po aktualizacji listy krajów] → numer w QSO się nie zmienia, więc wymaganie o niezmienności zapisanych danych DXCC jest zachowane.
- [Zmiana `add-lotw-qso-details` wdrożona wcześniej niż ta] → jej plan zakłada QSO bez `country`; kolejność jest zapisana w jej proposal i tasks.
