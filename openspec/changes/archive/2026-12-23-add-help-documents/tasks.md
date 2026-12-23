# Tasks

## 1. Dokument i odnośniki

- [x] 1.1 Włączyć funkcję `markdown` w zależności `iced` programu i zmienić `Message::OpenUrl` na `Cow<'static, str>` z otwieraniem tylko adresów `http` i `https` (D5). Weryfikacja: test, że `https://…` i `HTTP://…` są dopuszczone, a `shortcuts.md`, `file:///…` i `#sekcja` nie; test wpisu WARN o dokładnej treści ze spec i braku uruchomienia przeglądarki; istniejące testy okna O programie przechodzą.
- [x] 1.2 Dodać moduł widoku dokumentu z wbudowanymi `docs/README.md` i `CHANGELOG.md`, czcionką interfejsu, przewijaniem i tekstem dla pustego dokumentu w pl i en (D1, D3, D4). Weryfikacja: testy na przykładowym dokumencie z nagłówkiem, listą, tabelą, pogrubieniem i odnośnikiem: układ mieści się w szerokości okna, kliknięcie odnośnika daje `OpenUrl` z jego adresem, tekst jest widoczny w jasnym i ciemnym motywie; test pustego dokumentu w obu językach.

## 2. Okna i menu

- [x] 2.1 Dodać okna Pomoc i Lista zmian (D2) z tytułami w pl i en. Weryfikacja: test w obu trybach okien bez logu: polecenie otwiera osobne okno systemowe, ponowne go nie zamyka, oba okna są otwarte naraz, żadne nie jest ramką, zamknięcie działa, a tytuł to „Pomoc – OxiLog” i „Lista zmian – OxiLog”.
- [x] 2.2 Dodać polecenia do menu Pomoc w pasku menu i w menu systemowym macOS oraz opisać je w `README.md`. Weryfikacja: test kolejności „Help”, „Changelog”, „About OxiLog”, „Program log” w pasku, dostępności bez logu i braku tych poleceń w menu Okno; poprawiony test liczby pozycji menu Pomoc przechodzi.

## 3. Sprawdzenie całości

- [x] 3.1 Uruchomić wszystkie testy i clippy oraz `openspec validate add-help-documents --strict`. Weryfikacja: bez błędów i ostrzeżeń.
- [x] 3.2 Sprawdzić ręcznie na macOS oba okna z menu Pomoc: treść, przewijanie, pogrubienie z polskimi znakami, zmianę wyglądu przy otwartym oknie i kliknięcie adresu. Weryfikacja: zachowanie zgodne ze specyfikacją.
