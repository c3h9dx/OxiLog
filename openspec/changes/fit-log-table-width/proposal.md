# Proposal

## Why

Tabela QSO w oknach Log i Last QSO ma stałą szerokość (suma szerokości kolumn, około 1120 px). W szerszym oknie albo ramce po prawej stronie tabeli zostaje pusty pas, w którym nie ma nagłówków, pasków wierszy ani zaznaczenia. Wygląda to jak błąd i marnuje miejsce, które mogłoby poszerzyć kolumny.

## What Changes

- Tabela w oknach Log i Last QSO zajmuje **co najmniej całą szerokość okna**: gdy okno jest szersze niż suma szerokości kolumn, nadwyżka jest rozdzielana między kolumny proporcjonalnie do ich szerokości, a nagłówki, paski wierszy i zaznaczenie sięgają prawej krawędzi.
- Gdy okno jest węższe niż suma szerokości kolumn, zachowanie się nie zmienia: kolumny mają swoje szerokości, a tabelę przewija się w poziomie.
- Poza zakresem: zmiana szerokości kolumn myszą, ukrywanie i przestawianie kolumn, zapamiętywanie szerokości.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `log-view`: nowe wymaganie: tabela QSO wypełnia szerokość okna.

## Impact

- **Kod aplikacji** (`crates/app/src/table.rs`): szerokości kolumn liczone z dostępnej szerokości (widżet `responsive` iced) zamiast stałej sumy; czysta funkcja rozdzielająca nadwyżkę z testami. Okna Log i Last QSO dziedziczą zmianę, bo używają tej samej tabeli.
- **Zależności**: brak nowych.
- **Wydajność**: bez zmian; rysowane są nadal tylko widoczne wiersze (wymaganie „Wydajność listy”).
