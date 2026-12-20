# Propozycja: Dyplomy referencyjne (SOTA, POTA, WWFF, IOTA)

## Why

Okno Dyplomy pokazuje z list otwartych tylko SOTA. POTA, WWFF i IOTA mają tę samą budowę: referencja korespondenta w QSO, lista tylko zrobionych podmiotów, pasma i grupy emisji. Dane są już w logu i w zestawieniu, z którego korzysta okno. Wspólny mechanizm dla tych czterech dyplomów pozwala dodać trzy nowe bez powielania kodu SOTA.

## What Changes

- Wspólny mechanizm listy referencji. Dyplom definiuje tylko pole referencji w QSO, liczniki nagłówka i zestaw pasm. SOTA przechodzi na ten mechanizm bez zmiany wyglądu, poza literą fonii (niżej).
- Nowe dyplomy w oknie Dyplomy: **POTA**, **WWFF** i **IOTA**. Kolejność na liście: DXCC, SOTA, POTA, WWFF, IOTA.
- Każdy dyplom referencyjny ma tabelę z kolumnami Referencja, QSO, Pierwsza i pasmami. W komórkach są litery grup emisji w kolorach P/Z, a `.` oznacza brak łączności. Do tego pole szukania i stałe podsumowanie CW/Data/Phone/Mix wkd z kolumną Razem.
- Liczniki nagłówka:
  - SOTA: Szczyty, Asocjacje, Regiony (bez zmian);
  - POTA: Parki, Programy (część referencji przed „-”, np. `SP`);
  - WWFF: Obszary, Programy (część przed „-”, np. `SPFF`);
  - IOTA: Wyspy, Kontynenty (część przed „-”, np. `EU`).
- Zestawy pasm: POTA i WWFF od 160M do 70CM (jak SOTA), IOTA od 160M do 6M. Pasma spoza zestawu dochodzą z logu.
- Litera fonii zmienia się z F na **P** we wszystkich dyplomach referencyjnych, także w SOTA. Oznaczenia to C (CW), D (Data) i P (Phone), w kolejności C, D, P.
- Macierz DXCC przechodzi na te same oznaczenia co dyplomy referencyjne: litery grup C/D/P w kolorze stanu (potwierdzone, zrobione) zamiast P/Z, `.` dla braku. Przełącznik grupy emisji zostaje jako filtr: przy CW komórki pokazują tylko literę C, a ukrycie nierobionych działa dla wybranej grupy.
- Pod podsumowaniem każdego dyplomu, także DXCC, jest ta sama jednowierszowa legenda oznaczeń: liter, kolorów i `.`.
- QSO z kilkoma parkami POTA (`SP-0001,SP-0002`) liczy się w każdym z nich.

Poza zakresem:
- WAZ, WAC i WAS (zmiana 2);
- postęp do dyplomu, czyli kategorie, progi i braki (zmiana 3);
- nazwy i punkty referencji z zewnętrznych katalogów.

## Capabilities

### New Capabilities
<!-- brak -->

### Modified Capabilities
- `awards`:
  - lista dyplomów w oknie obejmuje POTA, WWFF i IOTA;
  - zestawy pasm nowych dyplomów;
  - wymagania listy szczytów SOTA uogólnione na dyplomy referencyjne;
  - liczniki nagłówka każdego dyplomu;
  - macierz DXCC z literami grup emisji (wspólne oznaczenia);
  - jedna legenda oznaczeń pod podsumowaniem każdego dyplomu.

## Impact

- `crates/app/src/awards.rs`: definicja dyplomu referencyjnego zamiast pól SOTA w stanie; stan dla czterech dyplomów z tych samych wierszy zestawienia.
- `crates/app/src/awards_view.rs`: jeden widok szczegółów dla dyplomów referencyjnych; lista dyplomów po lewej.
- Teksty pl/en nagłówków, README (sekcja Dyplomy).
- Bez zmian w rdzeniu, zapytaniu zestawienia i schemacie bazy.
- Zależność: delta modyfikuje wymagania capability `awards` ze zmiany `add-awards`, więc `add-awards` trzeba zarchiwizować przed archiwizacją tej zmiany.
