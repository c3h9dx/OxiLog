# Projekt ikony programu

## Context

`assets/icon.icns` zawiera rozmiary 16–1024 px (RGBA), w tym 256 i 512 px. Program otwiera okna przez `window::open(window::Settings { .. })` w `app.rs`: główne okno przy starcie i okna dodatkowe. Pakowanie robi `cargo-packager` 0.11 (`[package.metadata.packager]`, format `app`). Na macOS winit ignoruje ikonę okna, a Dock bierze ikonę z pakietu `.app`. Bez pakietu Dock pokazuje ikonę domyślną. Crate `png` jest w drzewie zależności przez `muda` (tylko macOS), a `objc2` 0.6 i `objc2-app-kit` 0.3 przez winit.

## Goals / Non-Goals

**Goals**

- Jedno źródło ikony (`icon.icns`), pliki pochodne w repozytorium, żeby budowanie na Windows i Linuksie nie wymagało narzędzi macOS.
- Ikona wbudowana w plik wykonywalny, bez czytania plików w czasie działania.

**Non-Goals**

- Pakiety `.msi` i AppImage oraz plik `.desktop` (zmiana `add-platforms`).
- Zmiana samej grafiki.

## Decisions

### D1. Pliki pochodne

Skrypt `assets/make-icons.sh` używa `iconutil -c iconset` i z wyniku tworzy:
- `icon-256.png` (kopia `icon_256x256.png`);
- `icon.ico` (format ICO z wpisami PNG 16, 32, 48 i 256 px; 48 px przez `sips -z` z 64 px).

Format ICO z wpisami PNG obsługuje Windows Vista i nowsze. Skrypt pisze nagłówek ICO samodzielnie (krótki Python bez dodatkowych bibliotek). Pliki pochodne są w repozytorium. Test sprawdza, że `icon-256.png` ma 256×256 px i kanał alfa.

### D2. Ikona okien

Moduł `icon.rs` zawiera:
- `include_bytes!("../../../assets/icon-256.png")`;
- `fn window_icon() -> Option<window::Icon>`, która dekoduje PNG crate'em `png` do RGBA i woła `window::icon::from_rgba`. Wynik jest liczony raz (`OnceLock`).

Błąd daje `None` i jeden wpis WARN (`log-icon-failed`). Obie funkcje otwierające okna ustawiają `icon: crate::icon::window_icon()`. Dekoder jest wydzielony (`fn decode(&[u8])`), żeby test mógł podać uszkodzone dane.

### D3. Dock na macOS

Przy starcie, w wątku głównym po utworzeniu aplikacji (w tym samym miejscu, w którym `menu_macos` instaluje menu), program ustawia ikonę Docka:
- `NSImage::initWithData` z `include_bytes!("../../../assets/icon.icns")`;
- `NSApplication::sharedApplication(mtm).setApplicationIconImage(Some(&image))`.

Uruchomiony z pakietu `.app` program ustawia ten sam obraz, który system i tak pokazuje, więc wynik jest taki sam. Zależności `objc2`, `objc2-app-kit` (funkcje `NSApplication`, `NSImage`) i `objc2-foundation` (`NSData`) są tylko dla macOS i mają wersje już używane przez winit.

### D4. Pakiety

- `cargo-packager`: `icons = ["../../assets/icon.icns", "../../assets/icon-256.png"]` w `[package.metadata.packager]`. Packager wybiera plik pasujący do formatu.
- Windows: `build.rs` z `winresource` (zależność budowania tylko dla `cfg(windows)`), który osadza `assets/icon.ico`. Na innych systemach `build.rs` nic nie robi.

## Risks / Trade-offs

- [Kanał alfa ikony ma w środku 253, a nie 255] → Ikona jest przezroczysta w około 1%, co jest niewidoczne. Grafiki nie zmieniamy, a operator może ją poprawić w źródle.
- [Brak maszyny z Windows do sprawdzenia `.exe`] → Na macOS da się sprawdzić tylko poprawność `icon.ico`, testem nagłówka i wpisów. Wynik w Eksploratorze trzeba sprawdzić ręcznie w zmianie `add-platforms`.
- [`build.rs` sprawdza system, na którym się buduje, a nie system docelowy] → Ikona trafia do `oxilog.exe` przy budowaniu na Windows, nie przy kompilacji z macOS lub Linuksa na Windows. Program buduje się na Windows natywnie (zmiana `add-platforms`).
