# Projekt

## Kontekst

`main.rs` uruchamia `iced::daemon` bez funkcji motywu, więc iced stosuje motyw systemu i dopasowuje do niego paski tytułu okien. Wszystkie widoki i style (`style.rs`, kolory oznaczeń, Mapa) biorą kolory z bieżącego `Theme` okna. Mapa wylicza kolory podkładu przy rysowaniu i odświeża pamięć podręczną po zmianie palety (wymaganie map-view „Odświeżenie mapy po przełączeniu motywu”). Menu Okno ma dwie implementacje: natywne menu macOS w `menu_macos.rs` (pozycje `muda` odświeżane w `NativeMenu::sync` na podstawie `MenuState`) i rysowany pasek menu w `menubar.rs` dla Windows i Linuksa, oba sterowane wspólnym `Command`.

## Cele i zakres

**Cele:** wybór System, Jasny albo Ciemny z menu Okno; natychmiastowe zastosowanie we wszystkich oknach; zapamiętanie w ustawieniach kopii programu.

**Poza zakresem:** własne palety i dodatkowe motywy iced, opcja w oknie Ustawień, zmiana wyglądu samego natywnego menu macOS (rysuje je system).

## Decyzje

1. **Ustawienie.** Nowe pole `Settings::theme` typu `ThemePref { System, Light, Dark }` z `#[default] System`. Struktura `Settings` ma już `#[serde(default)]`, więc starsze pliki wczytują się z System bez migracji wersji.
2. **Motyw programu.** `iced::daemon(...).theme(App::theme)`, gdzie `App::theme(&self, window::Id) -> Option<Theme>` zwraca `None` dla System, `Some(Theme::Light)` lub `Some(Theme::Dark)` dla wyboru wymuszonego. `None` zostawia w iced śledzenie motywu systemu i jego zmian, a iced sam ustawia motyw pasków tytułu okien. Bez dodatkowej subskrypcji `system::theme_changes`.
3. **Polecenie menu.** `Command::SetTheme(ThemePref)` niezależne od otwartego logu (`needs_log` = false). Obsługa zmienia `settings.theme` i zapisuje ustawienia tą samą ścieżką co inne zmiany z menu, np. tryb okien.
4. **Menu.** Na macOS podmenu „Wygląd” z trzema `CheckMenuItem` w menu Okno po przełączniku trybu osobnych okien; `MenuState` dostaje pole z bieżącym wyborem, a `sync` zaznacza dokładnie jedną pozycję. W `menubar.rs` trzy pozycje z ✓ przy bieżącej, za pozycją układu Standard/Contest. Etykiety z tłumaczeń (`menu-theme`, `menu-theme-system`, `menu-theme-light`, `menu-theme-dark`) z odświeżaniem przy zmianie języka jak pozostałe.
5. **Mapa i style.** Bez zmian: rysują się z palety bieżącego motywu, a Mapa ma już odświeżanie po zmianie palety. Test sprawdza, że przy zmianie wyboru funkcja motywu zwraca nową wartość dla każdego okna.

## Ryzyka i kompromisy

- Natywne menu macOS i okna dialogowe systemu (wybór pliku) zostają w motywie systemu. To ograniczenie platformy, opisane jako poza zakresem.
- Dwie implementacje menu mogą się rozjechać. Test stanu menu w `menubar.rs` i porównanie listy pozycji macOS z tą samą listą poleceń ograniczają to ryzyko.
