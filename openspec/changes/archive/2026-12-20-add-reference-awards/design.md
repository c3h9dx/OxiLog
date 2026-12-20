# Design: Dyplomy referencyjne

## Context

`AwardsState` (`crates/app/src/awards.rs`, zmiana `add-awards`) ma pola stanu SOTA: `sota: BTreeMap<String, Summit>`, `sota_summary` i `sota_seen`. Liczy je z `WorkedRow.refs.sota_ref`. Widok `sota_details` w `awards_view.rs` rysuje nagłówek, tabelę i podsumowanie SOTA. `WorkedRow.refs` (`ContactedRefs`) ma już `pota_ref`, `wwff_ref` i `iota`, więc nowe dyplomy nie wymagają zmian w rdzeniu ani w zapytaniu `worked_summary()`. Referencje są w logu walidowane (`hlog_core::refs`). Przecinek dopuszcza tylko POTA.

## Goals / Non-Goals

**Goals:**
- Jeden kod stanu i widoku dla czterech dyplomów referencyjnych. Dyplom różni się tylko danymi definicji.
- SOTA liczy dokładnie tak jak po `add-awards` i wygląda tak samo poza literą fonii (D4). Obecne testy SOTA przechodzą na wspólny mechanizm bez zmiany oczekiwań.

**Non-Goals:**
- Wspólny mechanizm dla list zamkniętych (DXCC, WAZ, WAC, WAS). Mają zbyt różne reguły (`docs/dyplomy_krotkofalarskie.md`) i zostają osobnymi definicjami w zmianie 2.
- Katalogi referencji (nazwy, punkty, ważność).

## Decisions

### D1. `RefAward` i definicja dyplomu referencyjnego
Nowy `enum RefAward { Sota, Pota, Wwff, Iota }` w `awards.rs` z metodami-definicjami:
- `field(&ContactedRefs) -> Option<&str>`: pole referencji w QSO;
- `bands() -> &'static [&'static str]`: stały zestaw pasm (D3 z `add-awards`; IOTA jak DXCC);
- `groups(reference) -> Vec<&str>`: klucze liczników nagłówka. Dla SOTA to część przed „/” i część przed „-”, dla pozostałych jedna część przed „-”;
- klucze tekstów nagłówka (`awards-sota-counts`, `awards-pota-counts`, …).

`Award` staje się `enum Award { Dxcc, Ref(RefAward) }` z `ALL` w kolejności DXCC, SOTA, POTA, WWFF, IOTA i `name()`.

Alternatywa: definicja jako struktura danych w stałej tablicy. Odrzucona, bo `match` w metodach jest równie krótki i sprawdzany przez kompilator przy dodawaniu wariantu.

### D2. `RefList` zamiast pól SOTA
Obecne pola SOTA przechodzą do `struct RefList { entries: BTreeMap<String, RefEntry>, summary: HashMap<SumKey, HashSet<String>>, seen: BTreeSet<String> }`. `Summit` zmienia nazwę na `RefEntry` z tymi samymi polami (`qsos`, `first`, `cells`). `AwardsState` trzyma `refs: [RefList; 4]`, indeksowane `RefAward as usize`. `add_row` dla każdego `RefAward` bierze `field()`, dzieli po przecinku, przycina, zamienia na wielkie litery i pomija puste, tak jak dziś SOTA. Dzięki temu POTA „two-fer” daje wpis w każdym parku. Metody `sota_*` przechodzą na `ref_*(RefAward, …)`. `totals(RefAward)` zwraca liczbę referencji i liczby różnych kluczy każdej grupy nagłówka.

### D3. Jeden widok szczegółów
`sota_details` zmienia się w `ref_details(state, RefAward, search)`. Nagłówek bierze tekst z definicji (`tr!` z argumentami liczników). Tabela i podsumowanie są wspólne. Stan widoku: `AwardsView.dxcc_search` zostaje, a `sota_search` przechodzi w `ref_search: [String; 4]`. Szukanie każdego dyplomu jest osobne.

### D4. Litera fonii
`Group::letter()` daje dla `Group::Phone` literę `P` zamiast `F`. Kolejność liter w komórce zostaje C, D, P (kolejność `Group` bez Mix). Litera P jest też symbolem „potwierdzone” w macierzy DXCC, ale dotyczy innego widoku. W komórce dyplomu referencyjnego stan pokazuje kolor, nie litera.

### D5. Wspólne oznaczenia i legenda
Macierz DXCC rysuje komórki tą samą funkcją co dyplomy referencyjne (`letters_cell`): litery grup C, D, P w kolorze stanu, `.` dla braku. `AwardsState` daje dla kraju i pasma listę `(litera, Status)` z map `dxcc_cells` dla grup CW, Data i Phone. Przy grupie innej niż Mix lista zawiera tylko literę tej grupy. `DxccRow.cells` zmienia typ na `Vec<Vec<(char, Status)>>`. Ukrycie nierobionych sprawdza niepuste komórki przy bieżącej grupie, jak dotąd. `status_cell` z P/Z znika.

Funkcja `legend()` buduje jeden wiersz pod podsumowaniem, poza przewijanym obszarem, wspólny dla wszystkich dyplomów: `C CW   D Data   P Phone   C potwierdzone   C zrobione   . brak`. Przykładowa litera „C” jest w kolorze danego stanu. Znaki rysuje `letters_cell`, więc czcionka i kolor zawsze zgadzają się z tabelą. Opisy pochodzą z tekstów pl/en.

### D6. Teksty
- Nowe klucze pl/en: `awards-pota-counts` („Parki { $refs }, programy { $groups }”), `awards-wwff-counts` („Obszary …, programy …”), `awards-iota-counts` („Wyspy …, kontynenty …”).
- Puste listy: `awards-ref-empty` („Brak łączności z referencjami { $award }.”) zastępuje `awards-sota-empty`.
- `awards-sota-counts` zostaje, z argumentami w nowym, wspólnym nazewnictwie.
- Legenda: `awards-legend-confirmed`, `awards-legend-worked`, `awards-legend-none`, `awards-legend-cw`, `awards-legend-data`, `awards-legend-phone`.

## Risks / Trade-offs

- [Zmiana nazw pól i typów psuje testy `add-awards`] → Testy SOTA przechodzą na nowe API w tym samym zadaniu, a ich oczekiwania zmieniają się tylko w literze fonii (D4).
- [Cztery listy zamiast jednej zwiększają koszt `add_row`] → Pomijalne: `WorkedRow` to kilka tysięcy wierszy, a referencja jest w małej części z nich.
- [IOTA bez kolumn UKF] → Łączności IOTA na UKF dodają kolumnę pasma spoza zestawu (zasada pasm dodatkowych), więc nic nie ginie.
