# Proposal

## Why

Przy kilku serwerach DX Cluster naraz okno Cluster ma trzy wady.
- **Tabela spotów:** ma stałą szerokość, więc w szerszym oknie po prawej zostaje pusty pas. To ten sam problem, który `fit-log-table-width` rozwiązuje dla tabeli QSO.
- **Źródło spotu:** nie widać, z którego serwera przyszedł spot.
- **Konsola:** jest jedna wspólna dla wszystkich serwerów. Odpowiedź na polecenie wysłane do jednego serwera ginie wśród linii z drugiego, a każda linia zaczyna się nazwą serwera w nawiasach.

## What Changes

- **Szerokość tabeli:** tabela spotów zajmuje co najmniej całą szerokość okna Cluster, tak jak tabela QSO w `fit-log-table-width`. W szerszym oknie nadwyżka jest rozdzielana między kolumny proporcjonalnie do ich szerokości. W węższym oknie tabelę przewija się w poziomie.
- **Kolumna Serwer:** nowa kolumna pokazuje nazwę serwera, z którego przyszedł spot.
  - Ten sam spot z dwóch serwerów jest nadal jednym wierszem, a kolumna wymienia oba serwery w kolejności nadejścia.
  - Nazwa jest bieżącą nazwą serwera z Ustawień.
- **Osobne historie konsoli:** każdy serwer ma własną historię konsoli: linie z serwera, wysłane polecenia i komunikaty o łączeniu.
  - Wybór serwera przy polu poleceń przełącza jednocześnie cel poleceń i pokazywaną historię.
  - Linie nie mają już prefiksu z nazwą serwera.
  - Historia rozłączonego serwera zostaje do zamknięcia programu i można ją oglądać, ale wysłać polecenia nie można.
- Poza zakresem:
  - zapisywanie historii konsoli na dysku;
  - wyszukiwanie w konsoli;
  - filtrowanie tabeli według serwera;
  - zmiana szerokości kolumn myszą.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `dx-cluster`:
  - wymaganie „Lista spotów”: dochodzi kolumna serwera, a tabela wypełnia szerokość okna;
  - wymaganie „Polecenia do clustera”: zamiast wspólnej konsoli osobna historia dla każdego serwera, przełączana razem z wyborem serwera.

## Impact

- **Zależność od innych zmian:**
  - Specyfikacja `dx-cluster` powstaje w zmianie `add-dx-cluster`, której jeszcze nie zarchiwizowano. Tę zmianę trzeba zarchiwizować po `add-dx-cluster`, bo delta modyfikuje jej wymagania.
  - Funkcja rozdzielająca szerokość kolumn jest wspólna z `fit-log-table-width`. Która zmiana zostanie wdrożona pierwsza, ta wprowadza funkcję, a druga z niej korzysta.
- **Kod aplikacji:**
  - `crates/app/src/cluster_view.rs`: kolumna Serwer, tabela w `responsive`, konsola z historią wybranego serwera.
  - `crates/app/src/cluster.rs`: `Console` dla każdego serwera.
  - `crates/app/src/app.rs`: historie konsoli w mapie według numeru serwera, wybór serwera przy konsoli obejmuje także rozłączone serwery z historią.
  - `crates/app/src/table.rs`: wspólna funkcja szerokości kolumn.
  - Tłumaczenia pl i en: nagłówek kolumny.
- **Kod wspólny** (`crates/core/src/spot.rs`): spot zna listę serwerów, z których przyszedł. `SpotList::add` przy powtórzeniu dopisuje serwer do istniejącego spotu.
- **Zależności zewnętrzne:** brak nowych.
- **Wydajność:** bez zmian. Pamięć rośnie o co najwyżej 500 linii konsoli na każdy serwer.
