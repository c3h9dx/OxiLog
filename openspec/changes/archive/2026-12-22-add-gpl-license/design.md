# Design

## Context

Motywacja jest w `proposal.md`. Stan sprawdzony przed zapisaniem planu:

- **`LICENSE`** jest identyczny z <https://www.gnu.org/licenses/gpl-3.0.txt>. Żaden `Cargo.toml` nie podaje licencji.
- **Okno „O programie”** (`about_view::view`) to kolumna: grafika wypełniająca wolne miejsce, nazwa, wersja i adres. Link używa `Message::OpenUrl(&'static str)`, a błąd przeglądarki trafia na pasek stanu.

## Goals / Non-Goals

**Goals:**

- Ta sama licencja i ten sam właściciel praw w README, metadanych i oknie „O programie”.

**Non-Goals:**

- Licencje w paczkach i noty bibliotek: zmiana `add-third-party-licenses`.

## Decisions

### D1. GPL-3.0-only

`license = "GPL-3.0-only"` w `[workspace.package]` i `license.workspace = true` w czterech pakietach. To decyzja właściciela: o przejściu na inną wersję ma decydować sam. Sekcja „Licencja” w `README.md` mówi wprost „wyłącznie w wersji 3”, bo sam plik `LICENSE` tego nie rozstrzyga.

Odrzucone: `GPL-3.0-or-later`, które pozwala odbiorcom wybrać przyszłą wersję napisaną przez FSF. Skutek wyboru: kodu dostępnego tylko na GPL v4 nie będzie można dołączyć.

### D2. Wiersze w oknie „O programie”

Pod adresem projektu dochodzą dwa wiersze małym tekstem:

| | Treść |
|---|---|
| Prawa (stała w kodzie) | © 2026 Kamil Palkowski (SQ8KFH) |
| `about-license`, pl | Licencja GNU GPL w wersji 3, bez żadnej gwarancji |
| `about-license`, en | GNU GPL version 3, with absolutely no warranty |

Grafika ma `height(Fill)`, więc zmniejszy się o wysokość tych wierszy, a okno zostaje 500 × 400. Link prowadzi do gnu.org, bo plik w prywatnym repozytorium daje błąd 404. Istniejące `Message::OpenUrl` obsługuje też błędy, więc nowych wpisów w Dzienniku nie ma.

## Risks / Trade-offs

- [Paczki nadal nie mają tekstu GPL ani not bibliotek] → uzupełnia to `add-third-party-licenses`; trzeba ją wdrożyć przed publicznym wydaniem.
- [Licencja obejmuje też grafiki z `assets`] → właściciel potwierdza prawa do nich przed upublicznieniem repozytorium; nic w kodzie tego nie sprawdzi.
- [Wydanej wersji GPL nie da się wycofać] → dotyczy tylko wydanych wersji; późniejsze właściciel może wydać na innych warunkach, dopóki jest jedynym autorem.
