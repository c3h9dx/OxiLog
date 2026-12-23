# Propozycja: porządek w oknie Ustawień

## Why

Okno Ustawień ma dziewięć kart, których przyciski zawijają się do dwóch rzędów, a niektóre karty mają jedno pole. Edycja Profilu QSO otwiera dodatkowe okno nad Ustawieniami, więc nie widać listy profili i trudno przechodzić między nimi.

## What Changes

- **Zakładki z podkreśleniem:** karty przełącza się zakładkami bez tła, w jednym rzędzie, z kreską pod wybraną. W zbyt wąskim oknie rząd przewija się w poziomie.
- **Siedem kart w kolejności:** Ogólne, Profile QSO, Radio, Cluster, Pasma i emisje, Komunikaty, Serwisy.
- **Karta Stanowisko znika:** nazwa stanowiska jest na karcie Ogólne, razem z opcją multi-op.
- **Pasma i emisje:** jedna karta zamiast kart Emisje i QRG. Zasady obu części się nie zmieniają.
- **Profile QSO na jednej karcie:** po lewej lista profili, po prawej pola wybranego profilu. Osobne okno „Profil QSO” znika.
- **Niezapisane zmiany profilu:** program pyta przed ich porzuceniem przy wyborze innego profilu i zamykaniu Ustawień.
- **Szersze osobne okno Ustawień**, żeby zmieścić zakładki oraz listę z polami.
- Poza zakresem: wygląd filtrów w oknie Dyplomy, zmiana pól Profilu QSO, treść kart Radio, Cluster, Komunikaty i Serwisy oraz ostrzeżenie o niezapisanym profilu przy zamykaniu programu albo logu.

## Capabilities

### New Capabilities

### Modified Capabilities

- `app-settings`: układ i kolejność kart, wygląd zakładek, miejsce nazwy stanowiska, wspólna karta Pasma i emisje, lista i edycja Profili QSO na jednej karcie.
- `band-map`: nazwa karty z granicami pasm i emisjami.
- `dx-cluster`: nazwa karty z granicami pasm.
- `workspace-windows`: pasek przewijania listy pól Profilu QSO w części okna.

## Impact

- `crates/app`: `ui.rs` (zakładki, karty), `state.rs` i `app.rs` (karty, stan edycji profilu), `windows.rs` (rozmiar), `style.rs`, tłumaczenia pl i en; README.
- Bez zmian w `crates/core`, bazie, pliku ustawień i zależnościach. Zmienia się tylko układ okna, więc nie ma nowych wpisów w Dzienniku; dotychczasowe wpisy o granicach pasm zostają.
- Niewdrożona zmiana `add-station-presence` umieszcza swoje pola na karcie Stanowisko, której już nie będzie. Jej plan trzeba poprawić przed wdrożeniem.
