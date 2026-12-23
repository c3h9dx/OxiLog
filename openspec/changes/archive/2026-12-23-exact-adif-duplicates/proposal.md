# Proposal

## Why

Import ADIF uznaje za duplikat rekord z tym samym znakiem, pasmem i emisją, którego czas różni się najwyżej o 5 minut, także od rekordu z tego samego pliku. Prawdziwe drugie QSO, np. powtórzone po błędzie w znaku lub raporcie, znika bez śladu, bo raport podaje samą liczbę duplikatów. Margines pomaga tylko wtedy, gdy tę samą łączność zapisano niezależnie w dwóch programach, a to rzadkość. Podwójny wpis widać w logu i można go usunąć, a brakującego łatwo nie zauważyć.

## What Changes

- Duplikat przy imporcie ADIF ma ten sam znak, pasmo, emisję i czas co do sekundy, tak samo w logu i w pliku.
- Gdy rekord ma `TIME_ON` bez sekund (`HHMM`), wystarczy ta sama minuta.
- Raport importu wymienia pominięte duplikaty: numer i dane rekordu oraz QSO z logu albo wcześniejszy rekord pliku, z którym się powtarza.
- Podsumowanie importu w Dzienniku podaje też liczbę duplikatów.

Poza zakresem:

- dopasowanie potwierdzeń LoTW, eQSL i kart (osobny mechanizm z tolerancją 30 minut),
- podwójnie zalogowane QSO w synchronizacji logów (`log-sync`, nadal 5 minut),
- zapis QSO na żywo z WSJT-X (już porównuje dokładny czas),
- pytanie użytkownika o pojedyncze duplikaty i wybór tolerancji w ustawieniach,
- nazwa Profilu QSO w pliku ADIF.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `adif-exchange`: reguła duplikatu, lista pominiętych duplikatów w raporcie i wpis podsumowania w Dzienniku.

## Impact

- **Rdzeń** (`crates/core`): odwzorowanie rekordu ADIF, import w `logbook.rs`, wynik importu; stała 5 minut zostaje tylko dla `log-sync`.
- **Program** (`crates/app`): raport importu, wpis w Dzienniku, tłumaczenia pl i en.
- **Baza, ustawienia, format eksportu i zależności:** bez zmian.
- **Dokumentacja:** `README.md`, „Import i eksport ADIF”.
