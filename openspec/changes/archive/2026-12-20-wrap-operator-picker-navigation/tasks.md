# Tasks

## 1. Zawijanie nawigacji

- [x] 1.1 Zmienić `move_operator_highlight` na zawijanie w obu kierunkach i zaktualizować test `operator_highlight_follows_visible_options`. Sprawdzić przejście z „brak operatora” na pierwszą pozycję i z powrotem, listę bez „brak operatora” (multi-op), listę jednoelementową i pustą.
- [x] 1.2 Dodać do testu przewijania sprawdzenie przeskoku z ostatniej pozycji długiej listy na pierwszą i z pierwszej na ostatnią. Zaktualizować README, jeśli opisuje zatrzymywanie na krańcach.
- [x] 1.3 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate wrap-operator-picker-navigation --strict`.

## Workflow follow-up

- Przed archiwizacją tej zmiany zarchiwizować `operator-picker-keyboard`.
