# Projekt

## Kontekst

`band_map_window` (`crates/app/src/bandmap.rs`) bierze spoty z `app.spots.spots()` i zostawia te z bieżącego pasma i widocznego zakresu. `SpotList` trzyma spoty od najnowszych (wstawianie według czasu; przy tej samej minucie później odebrany jest wcześniej) i łączy tylko duplikaty: ten sam znak, zgłaszający i czas, częstotliwość różna najwyżej o 1 kHz (dla WSJT-X dokładnie ta sama). Spot ma `mode: Option<&'static str>` z komentarza albo planu pasma.

## Cele i zakres

**Cele:** jeden podpis na Band Map dla pary znak i emisja, z najnowszego spotu.

**Poza zakresem:** lista spotów w oknie Cluster, łączenie duplikatów w `SpotList`, wygasanie spotów, inne pasma niż bieżące.

## Decyzje

1. **Filtr tylko w widoku Band Map.** `SpotList` i okno Cluster bez zmian (decyzja użytkownika: Cluster zostaje historią). Wybór spotów w `band_map_window` przechodzi do osobnej funkcji, testowanej bez interfejsu.
2. **Kolejność filtrów.** Najpierw spoty bieżącego pasma, potem pierwszy (najnowszy) spot dla każdej pary (znak, emisja), dopiero na końcu widoczny zakres. Dzięki temu najnowszy spot poza zakresem ukrywa starszy w zakresie: stacja jest już gdzie indziej.
3. **Klucz.** Znak DX (już wielkimi literami) i `mode`. Spoty bez rozpoznanej emisji (`None`) tej samej stacji tworzą jedną grupę, oddzielną od spotów z emisją.
4. **Najnowszy.** Pierwszy w kolejności `SpotList::spots()`, czyli najnowszy według czasu spotu, a przy tej samej minucie ostatnio odebrany. Spoty WSJT-X podlegają tej samej regule: dekody tej stacji na różnych przesunięciach dają jeden podpis.

## Ryzyka i kompromisy

- Spot ze starszym czasem przysłany później (np. z odpowiedzi `sh/dx`) nie zastępuje nowszego; to zamierzone, bo liczy się czas spotu.
- Gdy cluster zgłasza tę samą stację równolegle na dwóch częstotliwościach w tej samej emisji (np. split), Band Map pokaże tylko ostatnią.
