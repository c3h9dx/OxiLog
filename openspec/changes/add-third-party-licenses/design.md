# Design

## Context

Motywacja jest w `proposal.md`. Stan sprawdzony 2026-12-22:

- **Paczki:** `LICENSES` z licencją Hamlib jest w `.zip`, `.msi` i AppImage. AppImage ma też notę `libusb`. `OxiLog.app` nie ma żadnej. Żadna konfiguracja nie dodaje noty `winpthreads`, którego DLL jest w paczkach Windows.
- **Zależności:** wszystkie pakiety programu mają licencje zgodne z GPL v3. 76 pakietów nie ma w sobie pliku licencji.
- **Próba `cargo-about` 0.9.3** na tym `Cargo.lock`, bez sieci i dla trzech systemów naraz: 499 pakietów, 368 KB, ok. 25 s. Dwa przebiegi dały identyczny plik. Usunięcie MPL-2.0 z listy dało błąd z nazwą `option-ext` i kod wyjścia 1. Ok. 80 pakietów bez pliku licencji dostało wzór MIT z pustym autorem.

## Goals / Non-Goals

**Goals:**

- Jeden katalog w repozytorium zasila wszystkie paczki, tak jak `contests`.
- Budowanie i pakowanie nie wymagają nowych narzędzi.

**Non-Goals:**

- Okno z notami bibliotek w programie.
- Okno akceptacji licencji w `.msi`: GPL nie wymaga zgody na używanie programu.

## Decisions

### D1. Katalog `licenses`

| Plik | Zawartość | Skąd |
|---|---|---|
| `rust-crates.txt` | noty pakietów Rusta | generowany przez `cargo-about` |
| `rust-std.html` | noty biblioteki standardowej (ok. 1,5 MB) | `share/doc/rust/COPYRIGHT-library.html` z zestawu Rusta |
| `hamlib-libusb.txt` | noty i adresy źródeł Hamlib i `libusb` oraz tekst LGPL 2.1 | źródła obu projektów |
| `winpthreads.txt` | nota `libwinpthread-1.dll` | źródła mingw-w64 |

Pliki są w repozytorium, a nie generowane przy pakowaniu. Dzięki temu paczkę da się zbudować bez `cargo-about`, a zmiana licencji zależności jest widoczna w commicie. Ten sam zestaw trafia do każdej paczki, także nota `winpthreads`, której biblioteka jest tylko na Windows; pierwszy wiersz pliku to wyjaśnia.

Odrzucone: ręczna lista (499 pakietów) i osobne zestawy dla każdego systemu (trzy listy do pilnowania).

### D2. Generowanie i kontrola not

- `about.toml`: trzy systemy docelowe, bez zależności budowania i testów, pakiety projektu pominięte, lista uznanych licencji: MIT, Apache-2.0 (także z LLVM-exception), ISC, Zlib, BSD-2-Clause, BSD-3-Clause, BSL-1.0, CC0-1.0, Unicode-3.0, MPL-2.0, CDLA-Permissive-2.0.
- `about.hbs`: przy każdym pakiecie nazwa, wersja, autorzy z metadanych i adres źródeł, potem tekst licencji. To uzupełnia wzory z pustym autorem.
- `scripts/update-licenses.sh` tworzy `rust-crates.txt` i kopiuje `rust-std.html`. Z opcją `--check` generuje tylko noty pakietów do pliku tymczasowego i porównuje je z repozytorium.
- Generowanie działa z `--offline --locked`, po `cargo fetch --locked`. Wynik zależy wtedy tylko od `Cargo.lock`, a nie od stanu zewnętrznych serwisów.
- `ci.yml` dostaje osobne zadanie na Linuksie z przypiętą wersją 0.9.3, równoległe do testów.

`--check` nie porównuje `rust-std.html`: CI używa najnowszego stabilnego Rusta, więc każde jego wydanie psułoby przebieg bez zmiany w projekcie. Plik odświeża się razem z notami pakietów.

### D3. Miejsce w paczkach

`LICENSE` trafia do każdej paczki jako `OxiLog-GPL-3.0.txt`, obok plików z `licenses`:

| Paczka | Katalog | Sposób |
|---|---|---|
| `OxiLog.app` | `Contents/Resources/LICENSES` | `resources` w `crates/app/Cargo.toml` |
| AppImage | `usr/share/doc/oxilog/LICENSES` | `appimage.files`, każdy plik osobno |
| `.msi` | `LICENSES` obok programu | `resources` w `packager-windows.toml` |
| `.zip` | `LICENSES` obok programu | krok w `build.yml` |

W AppImage pliki są wymienione osobno, bo do tego samego katalogu trafia już cały `target/hamlib-bundle/LICENSES`. Pliki przygotowane przez skrypty Hamlib zostają bez zmian.

`scripts/check-licenses.sh <katalog LICENSES>` porównuje treść wszystkich plików z repozytorium, wzorem `check-contests.sh`, ale dopuszcza dodatkowe pliki ze skryptów Hamlib. `build.yml` uruchamia go dla trzech paczek, a na Linuksie zostają też obecne testy licencji Hamlib i `libusb`. Pakowanie `.msi` nie działa w CI, więc jego listę sprawdza się przy ręcznym budowaniu.

## Risks / Trade-offs

- [Każda zmiana `Cargo.lock` wymaga odświeżenia not] → CI podaje gotowe polecenie; generowanie trwa ok. 25 s.
- [Wzór licencji bez autora u części pakietów] → noty podają autorów z metadanych i adres źródeł. Pełniejszych danych pakiety nie publikują.
- [Ok. 2 MB tekstu w repozytorium] → alternatywą jest tworzenie not dopiero przy pakowaniu, ale wtedy każde pakowanie wymaga `cargo-about`. Wybór można zmienić przed wdrożeniem.
