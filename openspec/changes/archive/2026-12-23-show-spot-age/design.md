# Design

## Context

Motywacja: proposal.md, „Why”. Stan, który wyznacza rozwiązanie:

- `Spot::time` to sekundy UTC zaokrąglone w dół do minuty, bo serwer podaje samo `HHMM`; spoty z WSJT-X są zaokrąglane tak samo.
- `parse_line` przyjmuje czas do 5 minut późniejszy niż zegar komputera, więc wiek może wyjść ujemny.
- `ClusterTick` co 60 s usuwa stare spoty i przy okazji przerysowuje okna. Jego chwila nie zgadza się z początkiem minuty, więc sam pozwoliłby pokazywać wiek spóźniony prawie o minutę.

## Goals / Non-Goals

**Goals:**

- Wiek zgodny z limitem 60 minut, liczonym od tego samego czasu.

**Non-Goals:**

- Zapamiętywanie chwili odebrania spotu.

## Decisions

### D1. Wiek z czasu spotu

Funkcja w `cluster_view.rs` liczy pełne minuty z różnicy `unix_now()` i `Spot::time`; wynik poniżej 1, także ujemny, daje „Teraz”. `unix_now()` jest odczytywane raz na rysowanie tabeli, żeby wszystkie wiersze miały ten sam punkt odniesienia.

Rozważone: wiek od chwili odebrania. Odpowiedź `sh/dx` ze starszymi spotami pokazałaby wtedy wszystkie jako świeże.

### D2. Odświeżanie

`ClusterTick` przychodzi co 30 s zamiast co 60 s, więc wiek jest spóźniony najwyżej o 30 s. To wystarcza, bo wiek jest informacją pomocniczą. Usuwanie starych spotów to przejście po najwyżej 1000 pozycji, a oznaczenia spotów są liczone od nowa tylko wtedy, gdy coś ubyło.

Rozważone: budzenie dokładnie na początku minuty. Wymaga własnego strumienia czasu dla różnicy, której operator nie zauważy.

### D3. Teksty

„Wiek” / „Age” w nagłówku, „Teraz” / „Now” oraz „{ $count } min” w plikach Fluent. Kolumna zachowuje szerokość 52 px, w której mieści się „60 min”.

### D4. Bez wpisów w Dzienniku

Zmienia się tylko widok.

## Risks / Trade-offs

- [Spot zgłoszony pod koniec minuty pokazuje „1 min” już po kilku sekundach] → Serwer nie podaje sekund.
- [Zły zegar komputera zmienia wiek wszystkich spotów] → Ten sam zegar decyduje już o limicie 60 minut.
