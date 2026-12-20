# Propozycja ikony programu

## Why

OxiLog nie ma własnej ikony. Pakiet `.app` z `cargo-packager`, Dock, pasek zadań i okna pokazują ikonę domyślną systemu, więc programu nie da się szybko rozpoznać wśród innych. Operator przygotował ikonę w `assets/icon.icns` (rozmiary od 16 do 1024 px, z przezroczystością).

## What Changes

- `assets/icon.icns` jest źródłem ikony. Z niego powstają zapisane w repozytorium pliki pochodne:
  - `assets/icon-256.png` do ikony okien;
  - `assets/icon.ico` (16, 32, 48 i 256 px) dla Windows.
- Pakiet `.app` (`cargo packager`) dostaje ikonę z `assets/icon.icns`.
- Okna programu mają ikonę OxiLog: główne i każde dodatkowe okno systemowe. Widać ją na pasku zadań i w tytule okna na Windows i Linuksie.
- Na macOS program uruchomiony bez pakietu `.app` (np. `cargo run`) ustawia ikonę w Docku sam.
- Na Windows ikona jest wbudowana w plik `oxilog.exe`, więc widać ją w Eksploratorze.
- Nieudane wczytanie ikony nie zatrzymuje programu. Okno ma wtedy ikonę domyślną, a Dziennik dostaje wpis WARN.
- Skrypt `assets/make-icons.sh` (macOS: `iconutil`, `sips`) odtwarza pliki pochodne po zmianie `icon.icns`.

## Capabilities

### New Capabilities

- `app-icon`: ikona programu w oknach, Docku, pakiecie `.app` i pliku `.exe`.

### Modified Capabilities

## Impact

- `assets/`: `icon.icns`, pliki pochodne, skrypt.
- `crates/app/Cargo.toml`:
  - `icons` w konfiguracji `cargo-packager`;
  - zależność `png` do odczytu ikony (dziś jest tylko pośrednio, przez `muda` na macOS);
  - na macOS `objc2-app-kit` i `objc2-foundation`, które już są w drzewie zależności przez winit;
  - na Windows zależność budowania do zasobów `.exe`.
- `crates/app/src/app.rs` (ustawienia okien), nowy moduł `icon.rs`, `build.rs`, README.
- Pakiety `.msi` i AppImage zostają w zmianie `add-platforms`. Ta zmiana przygotowuje dla nich pliki ikony.
