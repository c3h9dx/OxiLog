# Propozycja: jednakowe tło okien w obu trybach

## Why

To samo okno, np. New QSO, ma przyciemnione tło w trybie jednookienkowym, a w wielookienkowym czysto białe. Różnica nie jest zamierzona: wynika z gotowego stylu ramek.

## What Changes

- **Osobne okna z tłem ramek:** w obu trybach osobne okna systemowe (także okno dialogowe z `add-dialog-window`) i New QSO w oknie głównym trybu wielookienkowego dostają to samo tło, które mają dziś ramki. W jasnym wyglądzie jest trochę ciemniejsze od bieli, a w ciemnym trochę jaśniejsze od tła okna.
- **Bez zmian:** ramki trybu jednookienkowego, pola tekstowe, okna dialogowe rysowane nad ramkami i ekran startowy.
- Poza zakresem: nowe motywy, wybór koloru tła i zmiana kolorów oznaczeń.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ui-theme`: jednakowe tło treści okien w obu trybach okien.

## Impact

- `crates/app`: wspólny styl tła w `style.rs` i jego użycie w `ui.rs`.
- Bez zmian w `crates/core`, bazie, ustawieniach i zależnościach. Zmiana dotyczy tylko wyglądu, więc nie dodaje wpisów do Dziennika.
