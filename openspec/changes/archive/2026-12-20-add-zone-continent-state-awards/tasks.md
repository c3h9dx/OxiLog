# Tasks

## 1. Dane z rdzenia

- [x] 1.1 Dodać `cont` i `state` do `WorkedRow`, `worked_summary()` (z `UPPER(TRIM(state))` w `GROUP BY`) i `dxcc_state::worked_row` (D1). Weryfikacja: test rdzenia, w którym QSO ze stanami „ny” i „NY” dają jeden wiersz ze stanem `NY` i kontynentem z QSO; pomiar `pomiar_stanu_100k` na kopii logu 100k poniżej 0,5 s.

## 2. Stan dyplomów zamkniętych

- [x] 2.1 Wprowadzić `ClosedAward`, `Key` i `ClosedList` (D2, D3). Przenieść na nie DXCC bez zmiany zachowania, dodać WAZ, WAC i WAS z pulami, kluczami, listą 50 stanów i licznikiem QSO z USA bez stanu. Reguła potwierdzenia per dyplom (eQSL tylko w WAZ). Weryfikacja: dotychczasowe testy DXCC przechodzą bez zmiany oczekiwań. Nowe testy według scenariuszy spec:
  - eQSL potwierdza strefę w WAZ, a kraj w DXCC nie;
  - AN poza WAC;
  - DC jako MD;
  - stan z Kanady poza WAS;
  - „QSO z USA bez stanu: 2”;
  - strefa spoza 1–40 pominięta;
  - podsumowanie WAZ z Razem 1.

## 3. Widok

- [x] 3.1 Zamienić `dxcc_details` na `closed_details(ClosedAward)` z kolumnami opisu z definicji i szukaniem po wszystkich kolumnach opisu, osobnym dla każdego dyplomu (D4). Ustawić kolejność `Award::ALL`. Weryfikacja: testy filtrów wierszy (szukanie „tex” w WAS, ukrycie nierobionych w WAC) i rozszerzony test aplikacji rysujący szczegóły każdego dyplomu.
- [x] 3.2 Dodać nagłówek „Potwierdzenia: …” w szczegółach każdego dyplomu oraz teksty pl/en, w tym nazwy kontynentów; nazwy stanów zostają po angielsku, jak na liście ARRL (D2, D5). Weryfikacja: test, że `confirmations()` daje eQSL tylko dla WAZ i „nie wymaga QSL” dla SOTA, POTA i WWFF; `cargo clippy --workspace --all-targets -- -D warnings` bez ostrzeżeń.

## 4. Dokumentacja

- [x] 4.1 Napisać `docs/awards.md` (D6) i uzupełnić sekcję Dyplomy w README o WAZ, WAC, WAS, nagłówek potwierdzeń i odnośnik do `docs/awards.md`. Weryfikacja: dokument opisuje każdy z ośmiu dyplomów zgodnie z zachowaniem okna i testami.

## 5. Sprawdzenie całości

- [x] 5.1 Uruchomić `cargo test --workspace` i `openspec validate add-zone-continent-state-awards`, a potem sprawdzić ręcznie z prawdziwym logiem: WAZ, WAC i WAS zgodne z polami w logu, licznik „QSO z USA bez stanu”, nagłówek potwierdzeń w każdym dyplomie. Weryfikacja: testy przechodzą, a operator potwierdza ręczne sprawdzenie.

## Workflow follow-up

- Archiwizować kolejno: `add-awards`, `add-reference-awards`, ta zmiana (delta modyfikuje wymagania z obu poprzednich).
