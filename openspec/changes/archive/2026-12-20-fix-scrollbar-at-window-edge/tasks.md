# Tasks

## 1. Wspólny przewijany obszar

- [x] 1.1 Dodać w `ui.rs` funkcję z D1: `scrollable` z `width(Fill)` i odstępem 12 px z prawej strony zawartości, ogólną względem renderera. Dopisać test z D3 (pusty renderer `()`, zawartość 300 px, limit 800 × 400 px, szerokość obszaru 800 px). Weryfikacja: `cargo test -p oxilog-app` przechodzi, w tym nowy test.
- [x] 1.2 Przenieść na tę funkcję wszystkie miejsca z tabeli w `design.md` (Context): New QSO (Standard i Contest), Edycja QSO, Ustawienia, lista pól Profilu QSO, raport, lista wyników importu, lista operatorów (z zachowaniem `OPERATOR_LIST_ID`), Contest, DXCC; usunąć ich własne odstępy `padding(right: 12)`. Weryfikacja: `grep -n "scrollable(" crates/app/src/*.rs` pokazuje tylko funkcję z D1 i miejsca, które już miały `.width(Fill)` (ekran startowy, Dziennik, Dyplomy, tabele, konsola Cluster); `cargo test --workspace` i `cargo clippy --workspace --all-targets -- -D warnings` przechodzą.

## 2. Sprawdzenie w programie

- [x] 2.1 W trybie jednookienkowym i wielookienkowym zmniejszyć okno New QSO (Standard i Contest) tak, żeby było szersze niż jego zawartość i za niskie. Weryfikacja: pasek przy prawej krawędzi okna; kółko myszy z kursorem między polami a krawędzią przewija zawartość; pasek nie zasłania pól, gdy okno jest wąskie.
- [x] 2.2 To samo sprawdzenie dla Edycji QSO, wszystkich kart Ustawień z listą pól Profilu QSO, okien Contest i DXCC, raportu po imporcie ADIF i listy operatorów (z przewijaniem do wyróżnionej pozycji strzałkami). Weryfikacja: w każdym oknie pasek przy prawej krawędzi, żaden element nie rozciąga się nienaturalnie na szerokość okna (ryzyko z `design.md`).
