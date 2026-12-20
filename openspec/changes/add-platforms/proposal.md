# Propozycja: Windows, Linux i CI

## Why

Program powstaje najpierw na macOS (decyzja w zmianie `add-log-core`, `design.md`, ryzyko „Niesprawdzone Windows, Linux X11 i Wayland”). Docelowo ma działać na Windows i Linuksie. Ta zmiana zbiera całą pracę platformową w jednym miejscu, żeby zmiany funkcjonalne (`add-log-core`, `add-workspace`) dało się zamykać bez czekania na sprzęt i środowiska innych systemów.

## What Changes

- Uruchomienie CI na GitHubie: istniejący przebieg na macOS (`.github/workflows/ci.yml`), a potem macierz Windows, macOS i Linux.
- Budowanie programu na macOS (Apple Silicon), Windows i Linuksie po każdym wysłaniu kodu na gałąź `dev` (nowy przebieg `.github/workflows/build.yml`). Wynikiem jest sam plik programu (`oxilog`, `oxilog.exe`) w archiwum, zapisany w artefaktach przebiegu, skąd można go pobrać ze strony GitHub Actions. To nie są instalatory: nie ma podpisu, paczki `.app` ani instalatora.
- Sprawdzenie programu na Windows, Linux X11 i Linux Wayland według kryteriów pracy z oknem z `add-log-core` (zadanie 9.8) oraz obu trybów okien z `add-workspace`.
- Sprawdzenie czytnikiem NVDA na Windows (interfejs UI Automation) i Orca na Linuksie: wstrzymane do czasu obsługi dostępności w iced (zmiana `switch-to-iced`).
- Paczki `.msi` (Windows) i AppImage (Linux).
- Powtórzenie testów integracyjnych z paczek na Windows i Linuksie.

Zmiana nie dodaje nowych zachowań programu, więc nie ma specyfikacji. Wymagania dotyczące wszystkich systemów są już w specyfikacjach zmian funkcjonalnych.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

Brak. Poprawki znalezione na Windows i Linuksie realizują istniejące wymagania.

## Impact

- `.github/workflows/ci.yml`: macierz trzech systemów, na Linuksie biblioteki systemowe iced (winit, wgpu).
- `.github/workflows/build.yml` (nowy): budowanie wersji release na trzech systemach i wysyłka archiwów do artefaktów GitHub Actions.
- `crates/app/Cargo.toml`: konfiguracja `cargo-packager` dla `.msi` i AppImage.
- `README.md`: wymagania i budowanie na Windows i Linuksie, pobieranie zbudowanego programu z artefaktów i uruchamianie niepodpisanego pliku (kwarantanna macOS, SmartScreen na Windows).
- Możliwe poprawki w UI, jeśli kod zawiera założenia działające tylko na macOS.
- Zadania przeniesione ze zmiany `add-log-core` (2.3 i grupa 11).
