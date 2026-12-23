# Design

## Context

Motywacja: proposal.md, „Why”. Stan, który wyznacza rozwiązanie:

- `Logbook::import_adif_named` trzyma w pamięci czasy QSO według klucza (znak, pasmo, emisja), wczytane przez `dup_keys`, i dopisuje do nich przyjęte rekordy. Szuka czasu w odległości `DUPLICATE_WINDOW_SECS`.
- Tej samej stałej używa `sync.rs` do podwójnie zalogowanych QSO.
- `to_qso` zamienia `TIME_ON` `HHMM` na czas z sekundami `00`, więc import nie wie, czy sekundy były w pliku.
- `ImportSummary` ma tylko liczbę duplikatów. Rekordy odrzucone są już listą, w raporcie ograniczoną do `REJECTED_SHOWN` (500).
- Dopasowanie potwierdzeń ma własny kod i stałą `MAX_DIFF_SECS` w `qsl.rs`.

## Goals / Non-Goals

**Goals:**

- Wynik porównania dwóch rekordów pliku nie zależy od ich kolejności.
- Import dużego pliku nadal nie odpytuje bazy dla każdego rekordu.

**Non-Goals:**

- Zapisywanie w bazie informacji, że czas QSO nie miał sekund.
- Zmiana `insert_qso_if_new` (WSJT-X).

## Decisions

### D1. Informacja o braku sekund z odwzorowania

`ImportedQso` dostaje znacznik, czy `TIME_ON` miał sekundy, ustawiany w `to_qso`. Tylko tam znana jest długość pola. Odrzucone: uznawanie czasu z sekundami `00` za niepełny. `183000` to także poprawny dokładny czas i takie QSO pomijałoby inne z tej samej minuty.

### D2. Porównanie

Indeks w pamięci zostaje. Wpis zawiera czas, znacznik braku sekund i pochodzenie: log albo numer rekordu. QSO z logu zawsze mają znacznik „z sekundami”. Dwa wpisy są tym samym QSO, gdy mają równy czas albo tę samą minutę, a co najmniej jeden nie ma sekund. Znacznik po obu stronach daje niezależność od kolejności w pliku.

Gdy pasuje kilka wpisów, raport pokazuje najpierw wpis z równym czasem, a potem najwcześniejszy. Wybór nie wpływa na to, czy rekord jest pominięty.

Odrzucone: mniejszy margines, np. 60 s. Nadal gubiłby prawdziwe QSO w zawodach, a czas `HHMM` i tak wymaga porównania minut, nie odległości.

### D3. Stała 5 minut tylko dla synchronizacji

`DUPLICATE_WINDOW_SECS` przechodzi do `sync.rs`, jedynego miejsca użycia. W synchronizacji dwa komputery tej samej stacji mogą niezależnie zapisać tę samą łączność, więc margines ma tam sens.

### D4. Lista duplikatów w wyniku

`ImportSummary.duplicates` z liczby staje się listą, tak jak `rejected`. Liczba to długość listy, więc nie mogą się rozejść. Raport używa wspólnego limitu 500 i istniejącego tekstu „… i N więcej”.

### D5. Dziennik

Wpis podsumowania dostaje `duplicates=`. Pojedyncze duplikaty nie mają wpisów, także DEBUG: ponowny import dużego logu zapełniłby Dziennik tysiącami wpisów o zwykłej sytuacji, a szczegóły są w raporcie.

## Risks / Trade-offs

- [Ta sama łączność zapisana w dwóch programach z różnym czasem wejdzie podwójnie] → Zamierzone: podwójny wpis widać i można go usunąć. README opisuje regułę.
- [Plik ze skrzynki eQSL wczytany przez „Importuj ADIF” ma czasy korespondentów i da więcej podwójnych QSO niż dziś] → README przypomina, że potwierdzenia wczytuje się osobnym poleceniem.
- [Dwa prawdziwe QSO z tą samą stacją w tej samej minucie w pliku bez sekund: drugie zostanie pominięte] → Takich rekordów nie da się odróżnić od powtórzenia; raport pokazuje pominięty rekord.
- [QSO zaimportowane kiedyś z pliku bez sekund ma w logu sekundy `00`, więc ten sam log z sekundami z innego pliku da podwójne QSO] → Rozwiązanie wymagałoby kolumny w bazie. Zostaje jako ograniczenie.
