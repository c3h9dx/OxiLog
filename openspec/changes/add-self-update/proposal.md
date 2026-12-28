# Propozycja: aktualizacja programu na żądanie

## Why

OxiLog nie ma jeszcze publicznych wydań ani sposobu na aktualizację: nową wersję trzeba znaleźć w artefaktach CI, rozpakować i ręcznie podmienić pliki. Przed pierwszym wydaniem program powinien umieć zaktualizować się sam, bo wersja bez tej funkcji zawsze będzie wymagała ręcznej wymiany.

## What Changes

- **Polecenie „Sprawdź aktualizacje…”** w menu Pomoc: okno pokazuje wynik, opis zmian nowej wersji i przycisk „Zaktualizuj i uruchom ponownie”.
- **Tylko na żądanie:** program nigdy nie sprawdza aktualizacji sam, ani przy starcie, ani w tle.
- **Podmiana programu** na macOS (`OxiLog.app`), Linuksie (AppImage) i Windows (instalator), razem z ponownym uruchomieniem.
- **Podpis aktualizacji** własnym, darmowym kluczem projektu. Program instaluje tylko paczki podpisane tym kluczem.
- **Instalator dla Windows** (`setup.exe`), bez praw administratora, z polskim i angielskim tekstem. Zastępuje `.msi`, który przestaje powstawać.
- **Wydania na GitHubie:** tag `v<wersja>` buduje i podpisuje paczki oraz tworzy szkic wydania, który autor publikuje ręcznie.
- **Inne sposoby instalacji** (`.zip`, program z katalogu budowania): okno wyjaśnia, dlaczego program nie zaktualizuje się sam, i otwiera stronę wydania.
- Poza zakresem:
  - sprawdzanie w tle, przypomnienia i ciche aktualizacje,
  - certyfikaty Apple i Microsoft: ostrzeżenia systemu przy pierwszym uruchomieniu zostają,
  - powrót do starszej wersji i kanał wersji testowych,
  - aktualizacje różnicowe,
  - macOS na procesorach Intel i Linux na ARM.

## Capabilities

### New Capabilities

- `program-updates`: sprawdzanie nowej wersji na żądanie, pobranie i sprawdzenie paczki, podmiana programu oraz wymagania wobec publikowanych wydań.

### Modified Capabilities

- `workspace-windows`: nowe polecenie „Sprawdź aktualizacje…” w menu Pomoc.
- `rig-control`: Hamlib dla Windows w `setup.exe` zamiast w `.msi`.
- `contests`: definicje zawodów w `setup.exe` zamiast w `.msi`.

## Impact

- `crates/app`: menu (także macOS), okno aktualizacji, zamykanie i ponowne uruchamianie programu, Dziennik, teksty pl/en.
- Nowa zależność: `cargo-packager-updater` 0.2.3 (Apache-2.0 albo MIT), a z nią druga wersja `reqwest` (0.12).
- Pakowanie: `packager-windows.toml` tworzy instalator NSIS zamiast `.msi`, z biblioteką Hamlib i definicjami zawodów; polskie teksty instalatora.
- CI: nowy przebieg `release.yml` i dwa sekrety GitHub Actions z kluczem. `build.yml` nadal tworzy paczki testowe bez podpisu.
- Dokumentacja: `README.md`, `docs/README.md` i opis przygotowania wydania.
- Zależność: `add-third-party-licenses` trzeba wdrożyć przed pierwszym publicznym wydaniem, ale nie przed rozpoczęciem tej zmiany.
- Baza danych bez zmian.
