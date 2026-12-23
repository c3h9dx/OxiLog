# Zadania

## 1. Tło okien

- [x] 1.1 Dodać `style::window` i użyć go w ramkach, osobnych oknach i New QSO trybu wielookienkowego (D1). Weryfikacja: testy obrazu lub stylu dla scenariuszy „New QSO w obu trybach”, „Okno zawsze osobne”, „Okno dialogowe” i „Zmiana wyglądu”, z kolorem sprawdzonym także w rogu okna; ekran startowy bez zmian.
- [x] 1.2 Rozszerzyć testy kontrastu oznaczeń o tło okien (D2). Weryfikacja: testy w `style.rs` przechodzą w obu wyglądach z dotychczasowymi progami.

## 2. Sprawdzenie całości

- [x] 2.1 Sprawdzić ręcznie wszystkie okna w obu trybach i obu wyglądach. Weryfikacja: tło jest takie samo w ramkach i osobnych oknach, bez białych pasów przy krawędziach i paskach przewijania.
- [x] 2.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate unify-window-background --strict`. Weryfikacja: wszystkie trzy przechodzą.

## Workflow follow-up

- Wdrożyć po `add-dialog-window`, bo tamta zmiana dodaje osobne okno dialogowe i przebudowuje `window_view`.
