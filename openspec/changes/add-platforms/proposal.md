# Propozycja: Windows, Linux i CI

## Why

Program powstaje najpierw na macOS (decyzja w zmianie `add-log-core`, `design.md`, ryzyko „Niesprawdzone Windows, Linux X11 i Wayland”). Docelowo ma działać na Windows i Linuksie. Ta zmiana zbiera całą pracę platformową w jednym miejscu, żeby zmiany funkcjonalne (`add-log-core`, `add-workspace`) dało się zamykać bez czekania na sprzęt i środowiska innych systemów.

## What Changes

- Uruchomienie CI na GitHubie: istniejący przebieg na macOS (`.github/workflows/ci.yml`), a potem macierz Windows, macOS i Linux.
- Budowanie programu na macOS (Apple Silicon), Windows i Linuksie po każdym wysłaniu kodu na gałąź `dev` (nowy przebieg `.github/workflows/build.yml`). Wynik trafia do artefaktów przebiegu, skąd można go pobrać ze strony GitHub Actions: paczka `OxiLog.app` na macOS, AppImage na Linuksie i archiwum `.zip` z `oxilog.exe` na Windows (zmiana decyzji użytkownika z `add-hamlib-platforms`). Paczki nie są podpisane certyfikatem wydawcy.
- Sprawdzenie programu na Windows i Linux X11 (bez Waylanda) według kryteriów pracy z oknem z `add-log-core` (zadanie 9.8) oraz obu trybów okien z `add-workspace`.
- Konfiguracja paczek `.msi` (Windows) i AppImage (Linux); ich końcowe sprawdzenie jest w zmianie `build-packages`.
- Powtórzenie testów integracyjnych z paczek na Windows i Linuksie.

- Wygląd „System” tylko na macOS; na Windows i Linuksie zostają Jasny (domyślny) i Ciemny.

Pozostałe wymagania dotyczące wszystkich systemów są już w specyfikacjach zmian funkcjonalnych.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `ui-theme`: wygląd System tylko na macOS, na Windows i Linuksie domyślny Jasny.

Inne poprawki znalezione na Windows i Linuksie realizują istniejące wymagania.

## Impact

- `.github/workflows/ci.yml`: macierz trzech systemów, na Linuksie biblioteki systemowe iced (winit, wgpu).
- `.github/workflows/build.yml` (nowy): budowanie wersji release na trzech systemach i wysyłka paczek (`.app`, AppImage) oraz archiwum Windows do artefaktów GitHub Actions.
- Konfiguracja `cargo-packager` dla `.msi` i AppImage w osobnych plikach `crates/app/packager-windows.toml` i `crates/app/packager-linux.toml` (podawanych w `--config`); paczka macOS zostaje w `crates/app/Cargo.toml`.
- `README.md`: wymagania i budowanie na Windows i Linuksie, pobieranie zbudowanego programu z artefaktów i uruchamianie niepodpisanej paczki (kwarantanna macOS, SmartScreen na Windows, prawo uruchamiania AppImage).
- Możliwe poprawki w UI, jeśli kod zawiera założenia działające tylko na macOS.
- Zadania przeniesione ze zmiany `add-log-core` (2.3 i grupa 11).
