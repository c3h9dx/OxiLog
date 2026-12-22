# Proposal

## Why

W paczce nie ma zawodów REF i UBA DX. Wymianę i Cabrillo da się dla nich zapisać już dziś, ale wynik wychodzi zły, bo definicja nie pozwala ograniczyć krajów w mnożniku, pominąć sekcji `XXX` ani liczyć prefiksów. Najbliższe terminy to 30–31.01.2027 (REF CW, UBA DX SSB) i 27–28.02.2027 (REF SSB, UBA DX CW).

## What Changes

- Mnożnik może być ograniczony do krajów korespondenta albo pomijać podane wartości wymiany.
- Nowy rodzaj mnożnika: prefiks znaku według zasad WPX.
- W paczce są cztery nowe definicje: REF CW, REF SSB, UBA DX CW i UBA DX SSB, dla obu stron zawodów, z eksportem Cabrillo.
- Odebrany departament francuski trafia też do `STATE`.
- Literówka w nazwie pola mnożnika jest błędem definicji, a nie cichym pominięciem ograniczenia.

Poza zakresem są: REF 160 m, kategorie dla nasłuchowców, premia procentowa UBA liczona przez organizatora, punkty za stacje `/MM` oraz definicja CQ WPX.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `contests`: zawężenie mnożnika, mnożnik prefiksowy, zawody REF i UBA DX, lista definicji w repozytorium i paczkach.
- `cabrillo-export`: zgłoszenia REF i UBA DX.

## Impact

- `crates/core/src/contest.rs`, `contest/state.rs` i nowy `contest/prefix.rs`.
- `crates/app/src/ui.rs`, `contest_view.rs` i tłumaczenia `pl.ftl`, `en.ftl`.
- `contests/ref-cw.ron`, `ref-ssb.ron`, `uba-dx-cw.ron`, `uba-dx-ssb.ron`, `contests/README.md`, `docs/contest-definitions.md`, `README.md`.
- Baza, zależności i skrypty paczek bez zmian.
- Zmiana opiera się na `add-pga-contests` (wpis grupy bez odstępu), którą trzeba zarchiwizować wcześniej.
