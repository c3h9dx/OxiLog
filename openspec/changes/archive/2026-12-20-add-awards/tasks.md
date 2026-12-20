# Tasks

## 1. Dane z rdzenia

- [x] 1.1 Dodać do `WorkedRow` pola `qsos` i `first` oraz `COUNT(*)` i `MIN(qso_time)` w `worked_summary()` (D1). Uzupełnić `DxccState::add_qso` i inne miejsca tworzące `WorkedRow`. Weryfikacja: test rdzenia, w którym dwa QSO w tej samej grupie dają `qsos == 2` i najwcześniejszy czas.
- [x] 1.2 Dodać `band::band_order` i `CtyList::entities()` (D3, D5). Weryfikacja: testy jednostkowe, w których kolejność 160M < 6M < 2M, nieznane pasmo daje `None`, a `entities()` zwraca każdy kraj listy z kontynentem.

## 2. Stan dyplomów

- [x] 2.1 Utworzyć `crates/app/src/awards.rs` z `AwardsState` (D2–D4): macierz DXCC per kraj, pasmo i grupa (Mix/CW/Data/Phone), szczyty SOTA z liczbą QSO, pierwszą datą i pasmami, zbiory podsumowań, zestawy pasm z pasmami dodatkowymi. Potwierdzenie tylko z LoTW/karty. Weryfikacja: testy jednostkowe odpowiadające scenariuszom spec (tylko eQSL → niepotwierdzone, kraj na dwóch pasmach → Razem 1, „CF” dla SOTA, wielkość liter referencji, liczniki asocjacji i regionów, pasmo 2M w DXCC poza zestawem, usunięty kraj pominięty).
- [x] 2.2 Podłączyć `AwardsState` w `state.rs` w tych samych miejscach co `DxccState` (wczytanie, `Reply::Worked`, zapisane QSO). Weryfikacja: test stanu, w którym zapis QSO z nowym krajem zwiększa licznik DXCC bez ponownego wczytania.

## 3. Okno Dyplomy

- [x] 3.1 Dodać `WindowKind::Awards` (osobne okno, wymaga logu, poza układami trybu pracy), wpis w menu macOS i Windows/Linux, tytuł i teksty pl/en (D6). Weryfikacja: test aplikacji jak `okno_dziennika_zawsze_osobne_i_bez_logu`, czyli okno systemowe w obu trybach i nigdy ramka. Rozszerzyć test `uklady_okien_trybu_pracy` o zachowanie otwartych Dyplomów przy zmianie trybu pracy.
- [x] 3.2 Zbudować widok: listę dyplomów z licznikami, szczegóły DXCC (nagłówek, tabela Prefiks/Kraj/Kont./pasma z P/Z/., przełącznik grupy, „ukryj nierobione”, szukanie, stałe podsumowanie 8 wierszy z Razem) i szczegóły SOTA (nagłówek z licznikami, szukanie, tabela Referencja/QSO/Pierwsza/pasma z C/D/F, podsumowanie 4 wierszy z Razem). Style jak w oknie głównym. Weryfikacja: testy funkcji filtrujących wiersze (ukrycie, szukanie, niezależność podsumowania od filtrów) oraz `cargo clippy --workspace --all-targets -- -D warnings` bez ostrzeżeń.
- [x] 3.3 Opisać okno Dyplomy w README (zasady liczenia, brak eQSL, pasma, filtry). Weryfikacja: sekcja istnieje i zgadza się z zachowaniem okna.

## 4. Sprawdzenie całości

- [x] 4.1 Uruchomić `cargo test --workspace` i `openspec validate add-awards`, a potem sprawdzić ręcznie z prawdziwym logiem: zgodność liczników DXCC z oknem DXCC przy wyłączonym eQSL, listę SOTA, czas otwarcia okna i odświeżenie po zapisie QSO na logu 100k. Weryfikacja: testy przechodzą, a operator potwierdza ręczne sprawdzenie.
