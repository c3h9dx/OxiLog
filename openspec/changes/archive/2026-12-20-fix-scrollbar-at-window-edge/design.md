# Design: pasek przewijania przy krawędzi okna

## Context

- W iced 0.14 `scrollable` ma domyślnie szerokość `Length::Shrink`: przyjmuje szerokość zawartości. Pasek pionowy rysuje się przy prawej krawędzi samego `scrollable`, więc przy węższej zawartości zaraz za nią.
- Domyślny pasek jest „pływający” (`Scrollbar` bez `spacing`): leży na zawartości, nie zabiera jej miejsca. Część okien zostawia mu miejsce odstępem 12 px z prawej (New QSO Standard, Edycja QSO, Dyplomy, Dziennik), inne nie.
- Miejsca z `scrollable` bez `.width(Fill)`:

| Okno | Miejsce |
|---|---|
| New QSO, układ Standard | `ui.rs`, `entry_panel` (koniec funkcji) |
| New QSO, układ Contest | `ui.rs`, `entry_panel` (gałąź Contest) |
| Edycja QSO | `ui.rs`, `edit_qso_window` |
| Ustawienia, wszystkie karty | `ui.rs`, `settings_contents` |
| Ustawienia, lista pól Profilu QSO | `ui.rs`, `profiles_tab` (wysokość 380 px) |
| Raport z polecenia | `ui.rs`, okno raportu (wysokość `Shrink`) |
| Import ADIF, lista wyników | `ui.rs`, `import_dialog` (stała wysokość) |
| Lista operatorów | `ui.rs`, `operator_dialog` |
| Contest | `contest_view.rs`, `contest_window` |
| DXCC | `dxcc_view.rs`, `dxcc_window` |

- Poprawne już są: ekran startowy, Dziennik, Dyplomy, tabele Log, Last QSO i Cluster (mają `.width(Fill)`).
- Zmiana dotyczy tylko układu. Nie dodaje ani nie zmienia ważnych działań programu, więc nie ma nowych wpisów w Dzienniku.

## Goals / Non-Goals

**Goals:**

- Jedno miejsce w kodzie, które tworzy pionowo przewijany obszar okna, żeby kolejne okna nie powtarzały błędu.
- Test, który pilnuje szerokości przewijanego obszaru.

**Non-Goals:**

- Zmiana wyglądu paska (szerokość, kolor, pasek wbudowany zamiast pływającego).
- Przewijanie poziome i tabele (Log, Last QSO, Cluster), które mają osobne wymagania.

## Decisions

### D1. Wspólna funkcja dla przewijanych obszarów

W `ui.rs` powstaje funkcja (np. `vscroll(content)`), która zwraca `scrollable` z `width(Fill)` i zawartością w kontenerze z odstępem 12 px z prawej. Wysokość ustawia wywołujący (`Fill`, `Shrink` albo stała), tak jak dziś. Funkcja jest ogólna względem renderera, żeby dało się ją sprawdzić w teście (D3).

Wszystkie miejsca z tabeli w Context przechodzą na tę funkcję. Własne odstępy `padding(right: 12)` w tych miejscach znikają, bo daje je funkcja. Lista operatorów zachowuje swój identyfikator (`OPERATOR_LIST_ID`) do przewijania do wyróżnionej pozycji.

Alternatywa: dopisać `.width(Fill)` w każdym miejscu. Odrzucona: nowe okno łatwo znowu zrobić bez niej, a odstęp dla paska byłby nadal niespójny.

### D2. Pływający pasek z odstępem zawartości

Zostajemy przy pływającym pasku i odstępie 12 px z prawej strony zawartości, tak jak w oknach, które już działają dobrze. Pasek nie zasłania pól, a wygląd okien się nie zmienia.

Alternatywa: `Scrollbar::spacing`, czyli pasek wbudowany, który zabiera miejsce zawartości. Odrzucona, bo zmieniłaby wygląd okien, które dziś są dobre.

### D3. Test układu bez okna

iced 0.14 ma pusty renderer `()` (`iced_core::renderer::null`), z którym da się policzyć układ widżetów bez okna. Test buduje obszar z funkcji D1 z zawartością o stałej szerokości 300 px, liczy układ przy limicie 800 × 400 px i sprawdza, że obszar ma szerokość 800 px. Ten sam test z gołym `scrollable` dawałby szerokość 300 px (stan sprzed zmiany).

## Risks / Trade-offs

- [Zawartość z elementami `Fill` w poziomie rozciągnie się teraz na całą szerokość okna] Np. pola z `width(Fill)` w Ustawieniach. → Przejrzeć każde okno po zmianie (zadanie 2.2); jeśli coś rozciąga się za bardzo, ograniczyć szerokość tego elementu, a nie obszaru przewijania.
- [Okno raportu ma wysokość `Shrink`] Szerokość `Fill` nie zmienia jego wysokości. → Sprawdzić raport po imporcie (zadanie 2.2).
