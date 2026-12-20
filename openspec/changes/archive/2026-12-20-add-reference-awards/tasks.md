# Tasks

## 1. Stan dyplomów referencyjnych

- [x] 1.1 Zmienić literę fonii z F na P (D4). Dodać `RefAward` z definicjami (pole, pasma, grupy nagłówka) i `RefList` (D1, D2). Przenieść na nie stan SOTA, zmienić `Award` na `Dxcc | Ref(RefAward)`. Weryfikacja: dotychczasowe testy SOTA w `awards.rs` przechodzą na nowym API, z jedyną zmianą oczekiwań: „CF” staje się „CP”. Nowe testy: two-fer POTA w dwóch wierszach, referencja WWFF tylko w WWFF, liczniki nagłówka POTA (3 parki, 2 programy), WWFF (3 obszary, 2 programy), IOTA (3 wyspy, 2 kontynenty), pasma IOTA bez 2M przy QSO na 20M.

## 2. Widok

- [x] 2.1 Zastąpić `sota_details` wspólnym `ref_details` (D3), dodać POTA, WWFF i IOTA na liście w kolejności DXCC, SOTA, POTA, WWFF, IOTA. Osobne szukanie dla każdego dyplomu, teksty pl/en (D6). Weryfikacja: test aplikacji `okno_dyplomow_osobne_i_z_logiem` rozszerzony o kolejność `Award::ALL`, osobne szukanie i rysowanie każdego dyplomu referencyjnego; `cargo clippy --workspace --all-targets -- -D warnings` bez ostrzeżeń.
- [x] 2.2 Przejść w macierzy DXCC na litery C/D/P w kolorach stanu z przełącznikiem grupy jako filtrem i dodać wspólną legendę pod podsumowaniem (D5). Weryfikacja: testy `awards.rs` dla komórki DXCC („C” potwierdzone i „D” zrobione przy Mix, tylko „D” przy Cyfr., „.” przy CW dla samego FT8) i ukrycia przy grupie CW; rysowanie widoku w teście aplikacji obejmuje legendę; ręcznie kolory i litery legendy zgadzają się z tabelą.
- [x] 2.3 Uzupełnić sekcję Dyplomy w README o POTA, WWFF i IOTA (liczniki nagłówka, pasma, two-fer, litery C/D/P także w DXCC, legenda). Weryfikacja: opis zgadza się z zachowaniem okna.

## 3. Sprawdzenie całości

- [x] 3.1 Uruchomić `cargo test --workspace` i `openspec validate add-reference-awards`, a potem sprawdzić ręcznie z prawdziwym logiem: SOTA bez zmian, POTA, WWFF i IOTA zgodne z referencjami w logu. Weryfikacja: testy przechodzą, a operator potwierdza ręczne sprawdzenie.

## Workflow follow-up

- Przed archiwizacją tej zmiany zarchiwizować `add-awards` (delta modyfikuje wymagania capability `awards`).
