# Propozycja zawijania nawigacji w oknie Operator

## Why

W oknie Operator skrót Cmd/Ctrl+↑/↓ zatrzymuje wyróżnienie na krańcach listy. Aby z pierwszej pozycji dojść do ostatniej, trzeba przejść przez całą listę. Zawijanie przyspiesza wybór przy dłuższej liście operatorów.

## What Changes

- Skrót z ↓ na ostatniej pozycji listy przenosi wyróżnienie na pierwszą pozycję, a skrót z ↑ na pierwszej pozycji przenosi je na ostatnią.
- Ostatnią pozycją jest „brak operatora”, gdy jest widoczny.
- Wyróżniona pozycja po przeskoku jest przewijana do widoku.
- Pierwszy ruch bez wyróżnienia, zatwierdzanie Enterem, Esc i pusta lista działają jak dotąd.

## Capabilities

### New Capabilities

### Modified Capabilities

- `operator-session` — nawigacja klawiaturą po operatorach zawija się na krańcach listy zamiast się zatrzymywać.

## Impact

- `crates/app/src/state.rs` — wyliczenie sąsiedniej pozycji w `move_operator_highlight` i test nawigacji.
- `crates/app/src/ui.rs` — bez zmian w kodzie; istniejące przewijanie do wyróżnienia obsługuje przeskok, co trzeba potwierdzić testem.
- README, jeśli opisuje zatrzymywanie na krańcach.
- Zmienia wymaganie dodane w `operator-picker-keyboard`, więc tamtą zmianę trzeba zarchiwizować wcześniej.
