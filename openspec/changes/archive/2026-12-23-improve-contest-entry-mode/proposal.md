# Proposal

## Why

W trybie Contest emisję trzeba dziś wpisać z klawiatury, choć zawody dopuszczają zwykle jedną albo dwie. Po zmianie emisji operator osobno przestawia radio i filtr Band Mapy, a w polach RST po przejściu z CW na SSB zostaje 599. Pole pasma powtarza to, co wynika z częstotliwości, a trzeci wiersz formularza jest przeładowany.

## What Changes

- W układzie Contest emisję wybiera się z listy. Lista pokazuje emisje z definicji zawodów, a gdy definicja ich nie podaje, emisje z karty Emisje w Ustawieniach, czyli te same co filtr Band Mapy.
- Wybór emisji z tej listy ustawia tę samą emisję w filtrze Band Mapy. Zmiana emisji w radiu i kliknięcie spotu filtra nie ruszają.
- Wybór emisji z tej listy przestawia też połączone radio na tę emisję, bez zmiany częstotliwości.
- Po zmianie emisji między fonią a CW lub cyfrową domyślny RST w polach zmienia się na 59 albo 599. Raport wpisany przez operatora zostaje.
- Lista emisji Band Mapy pokazuje w trybie Contest także emisje zawodów niezaznaczone na karcie Emisje, np. PSK w PGA-DIGI.
- Pole pasma znika z układu Contest. Pasmo wynika zawsze z częstotliwości, a bez częstotliwości QSO się nie zapisze.
- Przyciski Run i S&P oraz Zapisz przechodzą do osobnego, czwartego wiersza. Przyciski F1–F8 są w piątym.
- Definicja zawodów może nie podawać emisji. Dozwolone są wtedy wszystkie, tak jak już jest z pasmami.

Poza zakresem: układ Standard, wybór emisji skrótem klawiszowym oraz wpływ filtra Band Mapy na New QSO i radio.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `qso-entry`: wiersze układu Contest, lista emisji, RST po zmianie emisji i pasmo bez osobnego pola.
- `band-map`: lista emisji obejmuje emisje aktywnych zawodów, a filtr ustawia też wybór emisji w New QSO.
- `contests`: dozwolone emisje w definicji są opcjonalne.
- `rig-control`: emisja radia ustawiana z listy w New QSO; ręczna zmiana pasma dotyczy tylko układu Standard.

## Impact

- **Program** (`crates/app`): formularz w `ui.rs`, wybór emisji i zapis w `app.rs`, pasmo, RST i lista emisji w `contest_app.rs` i `state.rs`, polecenie zmiany emisji w `rig.rs`, lista i filtr w `bandmap.rs` i `settings.rs`.
- **Rdzeń** (`crates/core/src/contest.rs`): wczytywanie definicji i warunek emisji.
- **Baza, format ustawień, teksty interfejsu, definicje w `contests/` i zależności:** bez zmian.
- **Dokumentacja:** `README.md` i `docs/contest-definitions.md`.
- **Zgodność:** definicja bez emisji nie wczyta się w starszej wersji programu.
- **Kolejność:** `highlight-contest-entry-errors` zakłada układ z tej zmiany, więc wdraża się go po niej. `widen-contest-shortcuts` może wejść przed nią albo po niej.
