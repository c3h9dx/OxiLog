# Tasks

## 1. Wpis o pliku ustawień

- [x] 1.1 Wynik odczytu ustawień w `store.rs` (D1, D2). Weryfikacja: testy w katalogu tymczasowym: poprawny plik, brak pliku, błąd składni w znanym wierszu, zła wartość przy haśle bez jego treści w przyczynie, ścieżka będąca katalogiem jako błąd odczytu; istniejące testy odczytu ustawień przechodzą.
- [x] 1.2 Wpis przy starcie w `App::boot` (D3). Weryfikacja: test treści i poziomu wpisu dla każdego wyniku, także bez katalogu danych.
- [x] 1.3 README, sekcja „Dziennik programu”: wpis o pliku ustawień. Weryfikacja: opis zgodny ze specyfikacją.

## 2. Sprawdzenie całości

- [x] 2.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate log-settings-file --strict` bez błędów.
- [x] 2.2 Ręcznie w programie: zwykły start i ścieżka we wpisie w oknie Dziennik. Weryfikacja: wynik potwierdzony przez operatora.
