# Propozycja dopracowania okna wyboru operatora

## Why

Pozycje okna Operator mają obecnie niebieskie tło i stykają się ze sobą. Spójny styl z listą Dyplomów poprawi czytelność. Poza multi-op operator potrzebuje też skrótu do wybrania pustego operatora sesji.

## What Changes

- Pozycje listy bez wyróżnienia dostają ten sam styl tła co niewybrany dyplom. Pomiędzy wierszami pojawia się odstęp, a pozycja wskazana klawiaturą jest nadal wyraźnie wyróżniona.
- Esc w oknie Operator przy wyłączonej opcji multi-op działa jak wybór „brak operatora”. Po przyjęciu wyboru okno się zamyka, a operator sesji jest pusty.
- Gdy multi-op jest włączony, Esc pozostawia dialog otwarty i użytkownik nadal musi wybrać operatora.

## Capabilities

### New Capabilities

### Modified Capabilities

- `operator-session` — wygląd listy operatorów i obsługa Esc zależna od opcji multi-op.

## Impact

`crates/app/src/ui.rs` użyje stylu z listy Dyplomów i uwzględni odstęp w geometrii przewijania. `crates/app/src/app.rs` obsłuży Esc przez istniejącą ścieżkę wyboru operatora. Zmiana korzysta z wdrożonej nawigacji `operator-picker-keyboard`.
