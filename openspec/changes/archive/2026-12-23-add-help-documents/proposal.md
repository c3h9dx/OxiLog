# Proposal

## Why

Program nie ma pomocy ani listy zmian dostępnej z okna: operator musi szukać plików w repozytorium. Powstały na to dwa pliki, `docs/README.md` i `CHANGELOG.md`, a biblioteka interfejsu potrafi wyświetlać Markdown.

## What Changes

- **Pomoc → Pomoc** otwiera okno z treścią `docs/README.md`.
- **Pomoc → Lista zmian** (po angielsku „Changelog”) otwiera okno z treścią `CHANGELOG.md`.
- Oba dokumenty są częścią programu, więc działają bez internetu, bez otwartego logu i nie zależą od plików na dysku.
- Kliknięcie adresu internetowego w dokumencie otwiera przeglądarkę.

Poza zakresem: napisanie treści obu plików (dziś są puste), osobne wersje językowe, otwieranie w programie innych plików z `docs`, obrazy w dokumentach, wyszukiwanie w treści i skrót klawiszowy (F1 wysyła makro CW).

## Capabilities

### New Capabilities

- `help-documents`: okna Pomoc i Lista zmian z dokumentami wbudowanymi w program.

### Modified Capabilities

- `workspace-windows`: menu Pomoc dostaje polecenia „Pomoc” i „Lista zmian”.

## Impact

- **Kod:** `crates/app`: nowy moduł widoku dokumentu, `windows.rs`, `settings.rs` (rodzaje okien), `menubar.rs`, `menu_macos.rs`, `app.rs`, `ui.rs`, `about_view.rs` (wspólne otwieranie adresu), tłumaczenia pl i en.
- **Zależności:** funkcja `markdown` biblioteki `iced`, która dodaje pakiet `pulldown-cmark` (licencja MIT) i jego zależności.
- **Pliki:** `docs/README.md` i `CHANGELOG.md` stają się potrzebne do zbudowania programu, więc muszą być w repozytorium. Pakowanie bez zmian.
- **Dokumentacja:** `README.md`.
- **Baza i sieć:** bez zmian.
- **Inne otwarte zmiany:** noty z `add-third-party-licenses` muszą objąć nowe pakiety, jeśli powstaną wcześniej.
