# Propozycja: Hamlib na Windows i Linuksie

## Why

Połączenie bezpośrednie z radiem przez bibliotekę Hamlib (zmiana `add-hamlib-direct`) dostał na razie tylko macOS. Paczka `OxiLog.app` zawiera bibliotekę, a program szuka jej w Homebrew i MacPorts. Na Windows i Linuksie program zna dziś tylko nazwę biblioteki systemowej. Program pobrany z GitHub Actions nie ma więc połączenia bezpośredniego, a na Ubuntu 22.04 systemowa Hamlib 4.4 jest za stara. Podpowiedź portów szeregowych na Windows nie działa wcale. Teraz zmiana `add-platforms` przygotowuje paczki `.msi` i AppImage oraz archiwa z CI, więc Hamlib trzeba do nich dołączyć od początku.

## What Changes

- **Windows:** `libhamlib-4.dll` z oficjalnego wydania Hamlib dla Windows, razem z bibliotekami, których wymaga, trafia obok `oxilog.exe`. Dotyczy instalatora `.msi` i archiwum `.zip` z przebiegu `build.yml`.
- **Linux:** `libhamlib.so.4` w wersji 4.7.2, zbudowana w CI na Ubuntu 22.04, trafia do AppImage (`usr/lib`).
- **Artefakty `build.yml` (decyzja użytkownika):** zamiast samych plików programu przebieg wysyła paczkę `OxiLog.app` (macOS) i AppImage (Linux), obie z Hamlib. Windows zostaje przy archiwum `.zip`, teraz z DLL Hamlib.
- **Kolejność szukania biblioteki:** najpierw biblioteka dołączona do programu, potem biblioteka systemowa.
  - Windows: katalog programu, potem `PATH`.
  - Linux: `../lib` (AppImage), potem systemowe `libhamlib.so.4`.
  - Zmienna `OXILOG_HAMLIB` nadal wskazuje jedyną ścieżkę.
- **Minimalna wersja Hamlib** zostaje 4.5 (decyzja użytkownika). Systemowa Hamlib z Ubuntu 22.04 (4.3.1) daje jak dotąd opis „za stara”, ale AppImage ma własną 4.7.2.
- **Podpowiedź portów szeregowych:**
  - Windows: lista portów `COM` z systemu.
  - Linux: `/dev/ttyUSB*`, `/dev/ttyACM*` oraz stałe nazwy z `/dev/serial/by-id`.
  - Przykład w polu „Port albo adres” zależy od systemu: `COM3`, `/dev/ttyUSB0`, `/dev/cu.usbserial-0001`.
- **CI:** testy z prawdziwą biblioteką (model Dummy) na trzech systemach, z biblioteką wskazaną przez `OXILOG_HAMLIB`.
- **README:** Hamlib w paczkach Windows i Linuksa, port szeregowy na Linuksie (grupa `dialout`), licencja LGPL dołączonych bibliotek.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `rig-control`:
  - nowe wymaganie o bibliotece Hamlib dołączonej do programu na każdym systemie i o kolejności szukania;
  - nowe wymaganie o podpowiedzi portów szeregowych zależnej od systemu;
  - wpis Dziennika `Hamlib library loaded` podaje ścieżkę dołączonej biblioteki.

## Impact

- `crates/app/src/hamlib.rs`: `candidates()` dla Windows i Linuksa, `serial_ports()` dla Windows (`QueryDosDeviceW`) i `/dev/serial/by-id`.
- `crates/app/src/ui.rs`, `crates/app/locales/*.ftl`: przykład portu zależny od systemu.
- `crates/app/Cargo.toml`: zależność `windows-sys` z funkcją `QueryDosDeviceW`, tylko na Windows.
- Nowe pliki konfiguracji pakowania, podawane w `cargo packager --config`:
  - `crates/app/packager-windows.toml`: `resources` z DLL dla `.msi`;
  - `crates/app/packager-linux.toml`: `appimage.files` z `libhamlib.so.4` i `libusb-1.0.so.0`.
- `scripts/`:
  - pobranie i sprawdzenie Hamlib dla Windows (`bundle-hamlib-windows.ps1`);
  - zbudowanie Hamlib dla Linuksa (`bundle-hamlib-linux.sh`), do `target/hamlib-bundle` jak na macOS.
- `.github/workflows/ci.yml`: przygotowanie Hamlib i testy z `OXILOG_HAMLIB`.
- `.github/workflows/build.yml`: artefakty z Hamlib: `OxiLog.app` (macOS), AppImage (Linux) i `.zip` z DLL obok `oxilog.exe` (Windows). Zmienia decyzję D7 zmiany `add-platforms`, w której artefaktami były same pliki programu.
- Zależność od zmiany `add-platforms`: paczki `.msi` i AppImage (zadanie 3.1) oraz macierz CI (zadanie 1.2). Hamlib dochodzi do nich w tej zmianie.
- `README.md`.
