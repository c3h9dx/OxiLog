# Proposal

## Why

Repozytorium ma już plik `LICENSE` z tekstem GNU GPL v3, ale nic nie mówi, kto ma prawa do programu i która wersja licencji obowiązuje. Trzeba to uzupełnić przed upublicznieniem kodu.

## What Changes

- **Licencja programu:** GNU GPL wyłącznie w wersji 3 (`GPL-3.0-only`), bez zapisu „lub nowsza”. Właściciel praw: Kamil Palkowski (SQ8KFH). Zapis trafia do `README.md` i do metadanych czterech pakietów Cargo. Plik `LICENSE` zostaje bez zmian.
- **Okno „O programie”:** dwa nowe wiersze: prawa autorskie oraz licencja z informacją o braku gwarancji. Wiersz licencji jest linkiem do jej tekstu.

Poza zakresem: tekst GPL i noty bibliotek w paczkach (osobna zmiana `add-third-party-licenses`), podpisywanie programu i wydania na GitHubie, `CONTRIBUTING.md` i umowa CLA, nagłówki licencji w plikach źródłowych, przepisanie historii gita i upublicznienie repozytorium.

## Capabilities

### New Capabilities

- `licensing`: licencja OxiLog, właściciel praw i miejsca, w których projekt o tym informuje.

### Modified Capabilities

- `about-window`: okno pokazuje prawa autorskie, licencję i brak gwarancji.

## Impact

- **Program:** `crates/app/src/about_view.rs`, `crates/app/locales/pl.ftl` i `en.ftl`.
- **Metadane:** `Cargo.toml` i `Cargo.toml` czterech pakietów.
- **Dokumentacja:** `README.md`.
- **Pakowanie, CI, zależności, baza i sieć:** bez zmian.
