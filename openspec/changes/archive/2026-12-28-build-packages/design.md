# Design

## Context

- `.msi` buduje `cargo packager --release --config crates/app/packager-windows.toml`, a AppImage to samo polecenie z `packager-linux.toml`. Oba pliki, skrypty Hamlib i opis w `README.md` powstały w `add-platforms` i `add-hamlib-platforms`.
- AppImage i archiwum `.zip` dla Windows powstają też w GitHub Actions (`build.yml`). `.msi` buduje się tylko lokalnie.
- Operator potwierdził 2026-12-24 działanie `.msi` i AppImage. Potem doszła nota `libusb` w `bundle-hamlib-windows.ps1`, a skrypt po tej zmianie nie był jeszcze uruchomiony.

## Goals / Non-Goals

**Goals:** obie paczki z aktualnego kodu instalują się i uruchamiają.

**Non-Goals:** podpisywanie, `.msi` w GitHub Actions, inne formaty i wydania.

## Decisions

### D1. Bez zmian w sposobie pakowania

Zostają `cargo-packager` i osobne pliki konfiguracji dla Windows i Linuksa. Poprawiamy tylko to, co wykaże sprawdzenie.

## Risks / Trade-offs

- [`.msi` nie powstaje w GitHub Actions, więc błąd pakowania widać dopiero przy lokalnym budowaniu] → Sprawdzenie w zadaniu 1.1; budowanie `.msi` w przebiegu to osobna decyzja.
