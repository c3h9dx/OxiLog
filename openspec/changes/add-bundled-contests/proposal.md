# Proposal

## Why

Po pobraniu programu lista zawodów jest pusta: definicje trzeba ręcznie skopiować z repozytorium do katalogu danych. Ten katalog leży w `cache`, obok kopii danych z internetu, choć zawiera pliki użytkownika, których program nie potrafi odtworzyć.

## What Changes

- **Katalog użytkownika:** definicje zawodów użytkownika są czytane z `<katalog danych>/oxilog/contests` zamiast z `<katalog danych>/oxilog/cache/contests`. Program nie czyta już starego katalogu i nie przenosi z niego plików.
- **Definicje w paczce:** `OxiLog.app`, AppImage i `.zip` dla Windows z GitHub Actions zawierają pliki `contests/*.ron` z repozytorium. To samo dotyczy `.msi`, budowanego ręcznie.
- **Kolejność odczytu:** program czyta najpierw definicje z paczki, z miejsca wyznaczonego względem pliku programu, a potem z katalogu użytkownika. Plik użytkownika o tej samej nazwie zastępuje definicję z paczki, a plik o nowej nazwie dodaje zawody.
- **Licencje w AppImage:** teksty licencji Hamlib i `libusb` przechodzą z `usr/lib/oxilog/LICENSES` do `usr/share/doc/oxilog/LICENSES`. W paczkach dla Windows zostają w `LICENSES` obok programu.
- **Dziennik:** każde wczytanie definicji zapisuje, ile pochodzi z paczki, ile z katalogu użytkownika i które zostały zastąpione. Pominięty plik z błędem daje WARN.

Poza zakresem: edycja definicji w programie, ukrywanie zawodów z paczki, kopiowanie definicji do katalogu użytkownika przez program, pobieranie definicji z internetu, łączenie dwóch definicji pole po polu i zmiany w samych definicjach.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `contests`: dwa źródła definicji i pierwszeństwo pliku użytkownika, nowe położenie katalogu użytkownika, definicje w paczkach programu.
- `app-log`: wpisy o wczytaniu definicji zawodów i o pominiętych plikach.

## Impact

- **Rdzeń** (`crates/core/src/contest.rs`): złożenie dwóch katalogów definicji w jedną listę.
- **Program** (`crates/app/src/contest_app.rs`, `app.rs`): ścieżki obu katalogów, wczytanie przy starcie i przy wejściu w Contest, wpisy w Dzienniku.
- **Pakowanie:** `crates/app/Cargo.toml`, `packager-linux.toml`, `packager-windows.toml` i `.github/workflows/build.yml`.
- **Dokumentacja:** `README.md` i `contests/README.md`.
- **Dotychczasowi użytkownicy:** własne definicje z `cache/contests` trzeba raz przenieść ręcznie.
- **Zależności, baza i sieć:** bez zmian.
- **Inne otwarte zmiany:** `add-hamlib-platforms` (zadania 3.1 i 3.2) dotyczy tych samych plików pakowania i `build.yml`, ale innych wpisów. Żadna otwarta zmiana nie ma delty `contests` ani `app-log`.
