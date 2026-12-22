# Design: Hamlib na Windows i Linuksie

## Context

- **Ładowanie:** `crates/app/src/hamlib.rs` ładuje bibliotekę przez `libloading`, a `candidates()` daje kolejne ścieżki.
  - `OXILOG_HAMLIB` jest jedyną ścieżką, gdy jest ustawiona.
  - Pozostałe ścieżki: `exe/../Frameworks/libhamlib.4.dylib`, potem Homebrew, MacPorts i `/usr/local/lib`.
  - Na Windows sama nazwa `libhamlib-4.dll`, na Linuksie `libhamlib.so.4`.
  - Wymagana wersja: 4.5 lub nowsza (decyzja użytkownika: bez obniżania do 4.4).
- **Funkcje Hamlib:** wszystkie funkcje używane przez program są w Hamlib 4.4, 4.5 i 4.7 z tymi samymi sygnaturami (nagłówki tagów 4.4 i 4.5 sprawdzone przy tej propozycji). Pierwszeństwo dołączonej 4.7.2 nie zmienia więc kodu FFI.
- **Paczka macOS** (`add-hamlib-direct`, D6): `scripts/bundle-hamlib.sh` kopiuje biblioteki do `target/hamlib-bundle`, `cargo-packager` umieszcza je w `Contents/Frameworks` i podpisuje (`signing-identity = "-"`).
- **Pakowanie i CI** (`add-platforms`):
  - `.github/workflows/build.yml` buduje sam plik programu na `macos-latest`, `windows-latest` i `ubuntu-22.04` i pakuje go do `.tar.gz` albo `.zip`.
  - `.msi` i AppImage to zadanie 3.1 tej zmiany, jeszcze niezrobione.
  - `ci.yml` testuje tylko macOS.
- **cargo-packager 0.11.8:**
  - `resources` w `.msi` (WiX) leżą obok pliku programu.
  - `appimage.files` mapuje plik na ścieżkę w AppImage.
  - `appimage.libs` szuka tylko w `/usr/lib*`, a linuxdeploy dokłada zależności samego programu. Biblioteki ładowanej przez `dlopen` nie widzi.
- **Porty:** `serial_ports()` czyta `/dev`, z prefiksem `cu.` na macOS albo `ttyUSB` i `ttyACM` w pozostałych systemach. Na Windows nie znajduje nic.

## Goals / Non-Goals

**Goals:**

- Połączenie bezpośrednie działa na każdym systemie bez instalowania Hamlib, z paczki i z artefaktu `build.yml`.
- Te same testy z modelem Dummy przechodzą w CI na trzech systemach.

**Non-Goals:**

- Linux na ARM i Windows na ARM (jak w `add-platforms`).
- Podpisywanie DLL i `.msi` (osobna decyzja przy wydaniu, jak w `add-platforms`).
- Paczki `.deb` i Flatpak.

## Decisions

### D1. Windows: oficjalne wydanie Hamlib dla Windows

`scripts/bundle-hamlib-windows.ps1` pobiera `hamlib-w64-4.7.2.zip` z wydań na GitHubie (`Hamlib/Hamlib`).

- Pobrany plik sprawdza sumą SHA-256 zapisaną w skrypcie.
- Kopiuje do `target/hamlib-bundle` `bin/libhamlib-4.dll` i DLL, które ona importuje. Zależności ustala `objdump -p` (MinGW na runnerze) albo `dumpbin /dependents`. Lista sprawdzona w zadaniu 1.2 (tabela importów DLL z wydania 4.7.2): `libusb-1.0.dll` i `libwinpthread-1.dll`. `libgcc_s_seh-1.dll` jest w wydaniu, ale żadna z tych DLL jej nie importuje, więc nie trafia do paczki. Skrypt czyta importy sam (tabela importów PE), bez `objdump` i `dumpbin`.
- Skrypt kończy się błędem, gdy lista zależności różni się od zapisanej, tak jak `bundle-hamlib.sh` na macOS.

Alternatywa: budowanie Hamlib przez MSYS2 w CI. Odrzucona: dłużej, a oficjalne wydanie jest tym, czego używają inne programy na Windows.

### D2. Linux: Hamlib zbudowana w CI na Ubuntu 22.04

`scripts/bundle-hamlib-linux.sh` buduje Hamlib 4.7.2 ze źródeł. Tarball wydania jest sprawdzany sumą SHA-256.

- Konfiguracja: `--disable-static --without-cxx-binding --without-readline --without-xml-support`, z obsługą libusb.
- Instalacja do katalogu tymczasowego.
- Do `target/hamlib-bundle` kopiuje `libhamlib.so.4` (prawdziwy plik, nie dowiązanie) i `libusb-1.0.so.0` z systemu budującego.
- `patchelf --set-rpath '$ORIGIN'` sprawia, że Hamlib znajduje `libusb` obok siebie.

Uzasadnienie:

- Ubuntu 22.04 (najstarsze, D6 w `add-platforms`) ma Hamlib 4.3.1 (pakiet `libhamlib4 4.3.1-1build2`), więc jej nie użyjemy.
- Biblioteka zbudowana na glibc 2.35 działa tam, gdzie program.
- `libusb` dołączamy, bo nie każda dystrybucja ma ją domyślnie.

Alternatywa: biblioteka systemowa (zalecana w pytaniu do użytkownika). Odrzucona decyzją użytkownika: AppImage ma działać bez Hamlib w systemie.

### D3. Rozmieszczenie i kolejność szukania

| System | Paczka | Artefakt `build.yml` (D8) | Potem |
|---|---|---|---|
| macOS | `Contents/Frameworks/libhamlib.4.dylib` | ta sama paczka `.app` | Homebrew, MacPorts, `/usr/local/lib` |
| Windows | `libhamlib-4.dll` obok `oxilog.exe` (`.msi`, `resources`) | obok `oxilog.exe` w `.zip` | `libhamlib-4.dll` z `PATH` |
| Linux | `usr/lib/libhamlib.so.4` w AppImage (`appimage.files`), program w `usr/bin` | ten sam AppImage | systemowe `libhamlib.so.4` |

`candidates()` dodaje na Windows pełną ścieżkę `exe_dir/libhamlib-4.dll` przed samą nazwą. Na Linuksie dodaje `exe_dir/../lib/libhamlib.so.4` przed nazwą systemową.

Pełna ścieżka daje wpis Dziennika z prawdziwą lokalizacją. Windows szuka DLL importowanych przez `libhamlib-4.dll` najpierw w katalogu programu, więc zależności obok `oxilog.exe` wystarczają.

W AppImage plik programu jest w `usr/bin`, a `current_exe()` wskazuje zamontowany obraz, więc `../lib` działa bez `LD_LIBRARY_PATH`.

Kolejność „najpierw dołączona” jest taka sama jak na macOS.

Na Windows pełną ścieżkę program ładuje z flagą `LOAD_WITH_ALTERED_SEARCH_PATH`, więc DLL wymagane przez Hamlib system szuka w jej katalogu. Bez tego biblioteka wskazana przez `OXILOG_HAMLIB` spoza katalogu programu (np. testy w CI) nie ładuje się, bo `libusb-1.0.dll` nie ma obok pliku testów.

Hak `before-packaging-command` działa w `sh` na macOS i Linuksie, a w `cmd` na Windows, a `formats` dotyczy wszystkich systemów. Dlatego Windows i Linux mają osobne pliki konfiguracji pakowania (`crates/app/packager-windows.toml`, `crates/app/packager-linux.toml`, podawane w `--config`), a macOS zostaje przy `[package.metadata.packager]` w `Cargo.toml`. Plik z `--config` zastępuje konfigurację z `Cargo.toml`, więc powtarza wspólne pola i wersję programu. Hak Linuksa ustawia też prawa 0755 pliku `AppRun` w pamięci podręcznej cargo-packager. cargo-packager 0.11.8 zapisuje go z prawami 0764, a appimagetool odrzuca wtedy AppDir.

### D4. Porty szeregowe

- **Windows:** `QueryDosDeviceW` z pustą nazwą zwraca wszystkie urządzenia DOS. Program bierze z nich nazwy `COM<n>`, posortowane numerycznie.
  - Zależność: `windows-sys` z funkcją `Win32_Storage_FileSystem`, tylko na Windows. Crate jest już w drzewie zależności.
  - Program przekazuje Hamlib nazwę `COM10` bez przedrostka `\\.\`, bo Hamlib dodaje go sama. Sprawdza to zadanie 3.1 z prawdziwym portem.
- **Linux:** `/dev/ttyUSB*`, `/dev/ttyACM*` i dowiązania z `/dev/serial/by-id/*`. Stała nazwa nie zmienia się po ponownym podłączeniu, w przeciwieństwie do `ttyUSB0`.
- Przykład w polu „Port albo adres” zależy od systemu: `COM3`, `/dev/ttyUSB0`, `/dev/cu.usbserial-0001`.

Alternatywa: crate `serialport`. Odrzucona: na Linuksie wymaga `libudev` do wyliczania portów, a potrzebna jest tylko lista nazw.

### D5. CI: testy z prawdziwą biblioteką

W `ci.yml` (macierz z `add-platforms`, zadanie 1.2) przed testami jest krok przygotowania Hamlib:

- Linux: `bundle-hamlib-linux.sh`;
- Windows: `bundle-hamlib-windows.ps1`;
- macOS: MacPorts albo Homebrew (`brew install hamlib`) i `bundle-hamlib.sh`.

Testy dostają `OXILOG_HAMLIB=target/hamlib-bundle/<plik>`. Testy z modelem Dummy (`prawdziwa_biblioteka` i testy łącza w `rig.rs`) przestają się więc pomijać w CI.

Zbudowana Hamlib trafia do `actions/cache` z kluczem z wersji i sumy SHA-256, żeby nie budować jej przy każdym przebiegu.

### D6. Wpisy Dziennika

Nowych wpisów nie ma. Istniejący wpis INFO `Hamlib library loaded: <wersja> (<ścieżka>)` podaje ścieżkę z D3, a WARN przy niedostępnej bibliotece zostaje bez zmian. Test `kolejnosc_sciezek` sprawdza kolejność dla każdego systemu, a ręczne sprawdzenie wpis w Dzienniku.

### D7. Licencja

- Do `.msi`, AppImage i archiwum Windows trafia plik `LICENSES/hamlib-COPYING.LIB` (LGPL 2.1) i licencja `libusb`. W paczkach dla Windows katalog `LICENSES` leży obok programu, a w AppImage w `usr/share/doc/oxilog` (`add-bundled-contests` D6).
- README opisuje, jak podmienić bibliotekę: plik obok programu albo `OXILOG_HAMLIB`.

### D8. Artefakty `build.yml`

Decyzja użytkownika, zmieniająca D7 zmiany `add-platforms`: artefakty to paczki tam, gdzie paczka uruchamia się bez instalacji.

- macOS: `cargo packager --release -p oxilog-app` na `macos-latest`, z Hamlib z Homebrew (`brew install hamlib`, potem `bundle-hamlib.sh` w haku). Paczkę `OxiLog.app` pakujemy w `.tar.gz`, bo zip artefaktu gubi prawa i dowiązania.
- Linux: `cargo packager --release --config crates/app/packager-linux.toml` na `ubuntu-22.04`. AppImage jest artefaktem bez dodatkowego archiwum.
- Windows: archiwum `.zip` z `oxilog.exe`, DLL Hamlib (`bundle-hamlib-windows.ps1`, z `actions/cache`) i licencjami. `.msi` buduje się lokalnie.

Na macOS i Linuksie Hamlib przygotowuje hak pakowania, więc `build.yml` nie trzyma jej w `actions/cache` (Linux buduje ją przy każdym przebiegu, około minuty). `cargo-packager` instaluje się raz i trafia do pamięci podręcznej `Swatinem/rust-cache` (`~/.cargo/bin`). Archiwum `lib/` obok programu na Linuksie znika, więc `candidates()` nie szuka już `exe_dir/lib`.

## Risks / Trade-offs

- **[Zależności DLL inne niż oczekiwane]** Wydanie Hamlib dla Windows może zmienić zestaw DLL. → Skrypt porównuje listę i kończy się błędem; przy nowej wersji Hamlib poprawiamy listę i sumę SHA-256.
- **[Biblioteki MinGW obok programu]** `libgcc_s_seh-1.dll` i `libwinpthread-1.dll` mogą kolidować z innymi kopiami w `PATH`. → Katalog programu ma pierwszeństwo przy ładowaniu, więc ładowane są nasze.
- **[Prawa do portu na Linuksie]** Użytkownik spoza grupy `dialout` (albo `uucp`) nie otworzy portu. Hamlib zgłasza wtedy zwykły błąd wejścia-wyjścia, a program pokazuje „brak połączenia” i ponawia. → Opis w README. Rozpoznawanie tej przyczyny w programie to osobna zmiana, jeśli będzie potrzebna.
- **[glibc]** Biblioteka z Ubuntu 22.04 wymaga glibc 2.35 lub nowszej, tak jak program. → Jak w `add-platforms`, D6.
- **[Rozmiar]** Hamlib z zależnościami to kilkanaście MB na każdym systemie. → Akceptowane; bez bibliotek nie ma połączenia bezpośredniego.
- **[Zależność od `add-platforms`]** `.msi`, AppImage i macierz CI powstają w `add-platforms`. → Zadania tej zmiany dotyczące paczek zaczynają się po zadaniach 1.2 i 3.1 tamtej zmiany albo razem z nimi. Kod, skrypty i porty można zrobić wcześniej.
