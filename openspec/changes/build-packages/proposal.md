# Propozycja: budowanie paczek

## Why

Zadanie 3.1 zmiany `add-platforms` łączyło paczki `.msi` i AppImage ze sprawdzaniem programu na Windows i Linuksie. Konfiguracja paczek już jest, a zostało zbudowanie i sprawdzenie ich z aktualnego kodu. Osobna zmiana pozwala zamknąć `add-platforms` bez czekania na paczki.

## What Changes

- Zbudowanie i sprawdzenie instalatora `.msi` (Windows) i AppImage (Linux) z aktualnego kodu, poleceniami z `README.md`.
- W `.msi` nowa nota licencyjna `libusb` z `scripts/bundle-hamlib-windows.ps1`.

Poza zakresem: podpisywanie paczek, `.msi` w artefaktach GitHub Actions, inne formaty (`.deb`, Flatpak) i wydania (GitHub Releases).

Zmiana nie dodaje zachowań programu, więc nie ma specyfikacji.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

Brak.

## Impact

- `crates/app/packager-windows.toml`, `crates/app/packager-linux.toml` i skrypty `scripts/bundle-hamlib-*`: poprawki tylko wtedy, gdy sprawdzenie je wykaże.
- `README.md`, sekcja „Pakowanie”: poprawki, jeśli polecenia się nie zgadzają.
- `add-third-party-licenses` zmienia te same pliki pakowania i dodaje do paczek pozostałe licencje.
