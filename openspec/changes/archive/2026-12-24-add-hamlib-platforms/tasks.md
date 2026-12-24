# Tasks

## 1. Biblioteki Hamlib dla Windows i Linuksa

- [x] 1.1 Napisać `scripts/bundle-hamlib-linux.sh`, który buduje i kopiuje Hamlib według D2:
  - pobranie Hamlib 4.7.2 ze sprawdzeniem SHA-256;
  - konfiguracja i instalacja do katalogu tymczasowego;
  - `libhamlib.so.4` i `libusb-1.0.so.0` w `target/hamlib-bundle`;
  - `patchelf --set-rpath '$ORIGIN'`;
  - sprawdzenie zależności przez `ldd` (poza glibc tylko `libusb` obok).

  Weryfikacja: na Ubuntu 22.04 (CI albo maszyna wirtualna) `OXILOG_HAMLIB=target/hamlib-bundle/libhamlib.so.4 cargo test -p oxilog-app hamlib` przechodzi bez pominięcia `prawdziwa_biblioteka`.
- [x] 1.2 Napisać `scripts/bundle-hamlib-windows.ps1` według D1:
  - pobranie `hamlib-w64-4.7.2.zip` ze sprawdzeniem SHA-256;
  - skopiowanie `libhamlib-4.dll` i importowanych przez nią DLL do `target/hamlib-bundle`;
  - porównanie z zapisaną listą zależności i ustalenie tej listy przy pierwszym uruchomieniu.

  Weryfikacja: na `windows-latest` test z `OXILOG_HAMLIB` przechodzi bez pominięcia, a skrypt kończy się błędem po usunięciu jednej DLL z listy. Wynik: przebieg CI 50920668505 na `windows-latest` (skrypt, SHA i trzy DLL) i 50926875685 (`prawdziwa_biblioteka` bez pominięcia); błąd przy brakującej DLL, złej liście i złej sumie sprawdzony pod PowerShell 7.7.1 na Linuksie.

## 2. Kod programu

- [x] 2.1 `candidates()` według D3: na Windows `exe_dir/libhamlib-4.dll` przed samą nazwą, na Linuksie `exe_dir/../lib/libhamlib.so.4` przed `libhamlib.so.4` (`exe_dir/lib` usunięte w zadaniu 3.2). Weryfikacja: test `kolejnosc_sciezek` rozszerzony o oczekiwaną listę dla każdego systemu (`cfg`) przechodzi; `OXILOG_HAMLIB` dalej jest jedyną ścieżką.
- [x] 2.2 `serial_ports()` według D4:
  - Windows: `QueryDosDeviceW` i nazwy `COM<n>` posortowane numerycznie;
  - Linux: dodatkowo `/dev/serial/by-id/*`.

  Funkcje filtrujące i sortujące nazwy wydzielić tak, żeby dało się je testować na każdym systemie. Weryfikacja: testy dla listy z `COM1`, `COM10`, `COM3` i innymi urządzeniami (wynik `COM1`, `COM3`, `COM10`) oraz dla katalogu z `ttyUSB0`, `ttyS0` i `by-id` (bez `ttyS0`) przechodzą.
- [x] 2.3 Przykład w polu „Port albo adres” zależny od systemu (`COM3`, `/dev/ttyUSB0`, `/dev/cu.usbserial-0001`), w `ui.rs` i ewentualnie w `settings-rig-device-note` w obu plikach `.ftl`. Weryfikacja: `cargo test` i `cargo clippy --workspace --all-targets -- -D warnings` przechodzą na macOS; widok karty CAT sprawdzony w zadaniu 3.1.

## 3. Paczki, archiwa i CI

- [x] 3.1 Zrobić paczki z Hamlib (razem z zadaniem 3.1 zmiany `add-platforms` albo po nim):
  - osobne pliki konfiguracji pakowania (D3): `crates/app/packager-windows.toml` z `resources` z DLL dla `.msi` i `crates/app/packager-linux.toml` z `appimage.files` z `usr/lib/libhamlib.so.4` i `usr/lib/libusb-1.0.so.0`; macOS zostaje przy `[package.metadata.packager]` w `crates/app/Cargo.toml`;
  - przygotowanie biblioteki w `before-packaging-command` każdej z tych konfiguracji;
  - pliki licencji według D7.

  Weryfikacja na każdym systemie bez Hamlib w systemie, z paczki:
  - karta CAT pokazuje połączenie bezpośrednie;
  - model Dummy się łączy, a Dziennik ma `Hamlib library loaded` ze ścieżką z D3;
  - podpowiedź portów pokazuje port USB (Windows `COM`, Linux `/dev/serial/by-id`);
  - z prawdziwym radiem na porcie `COM10` lub wyższym (jeśli dostępny) albo na zwykłym porcie USB odczyt częstotliwości działa.

  Wynik: operator potwierdził 2026-12-24 działanie na Windows (`.msi`) i Linuksie (AppImage), bez podania szczegółów. Nota licencyjna `libusb` w paczkach Windows dodana tego samego dnia w `bundle-hamlib-windows.ps1`, skrypt po tej zmianie jeszcze nie był uruchomiony.
- [x] 3.2 Artefakty z Hamlib w `build.yml` (D8):
  - macOS: `brew install hamlib`, `cargo packager --release -p oxilog-app`, `OxiLog.app` w `.tar.gz`;
  - Linux: `cargo packager --release --config crates/app/packager-linux.toml`, AppImage jako artefakt;
  - Windows: Hamlib z `actions/cache` (D5), DLL obok `oxilog.exe` w `.zip`, pliki licencji;
  - usunięcie `exe_dir/lib/libhamlib.so.4` z `candidates()` (archiwum Linuksa znika).

  Weryfikacja: pobrane artefakty uruchomione na systemie bez Hamlib (macOS bez Homebrew i MacPorts w ścieżce szukania, Windows, Linux) łączą się z modelem Dummy, a wpis `Hamlib library loaded` wskazuje bibliotekę z artefaktu. Wynik: macOS sprawdzony 2026-12-24 na artefakcie `oxilog-0.1.0-1510dc4-macos-arm64` (przebieg Build 51574752742, pusty katalog domowy): `Hamlib library loaded: Hamlib 4.7.2 (…/OxiLog.app/Contents/MacOS/../Frameworks/libhamlib.4.dylib)`, połączenie z Dummy; Windows i Linux potwierdził operator 2026-12-24.
- [x] 3.3 Dodać przygotowanie Hamlib i `OXILOG_HAMLIB` do testów w `ci.yml` na trzech systemach (D5; macierz z zadania 1.2 zmiany `add-platforms`). Weryfikacja: w logu przebiegu na każdym systemie nie ma komunikatu „pominięte: brak biblioteki Hamlib w systemie”, a przebieg kończy się sukcesem. Wynik: przebieg CI 50931063992 (commit `5820919`) zielony na trzech systemach, `prawdziwa_biblioteka` bez pominięcia.

## 4. Dokumentacja

- [x] 4.1 Zaktualizować `README.md`, sekcje „Sterowanie radiem (Hamlib)” i pakowania:
  - Hamlib w `.msi`, AppImage, `.app` i archiwum Windows;
  - kolejność szukania biblioteki (D3);
  - porty na Windows i Linuksie oraz grupa `dialout` (`uucp` w Arch);
  - skrypty przygotowania biblioteki;
  - licencja i podmiana biblioteki (D7);
  - minimalna wersja 4.5 i Ubuntu 22.04 z systemową 4.3.1.

  Weryfikacja: polecenia z README wykonane na Linuksie prowadzą do AppImage z działającym połączeniem bezpośrednim. Wynik: potwierdził operator 2026-12-24.
