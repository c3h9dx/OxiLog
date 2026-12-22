# Tasks

## 1. Noty bibliotek

- [ ] 1.1 Dodać `about.toml`, `about.hbs` i `scripts/update-licenses.sh` z opcją `--check` (design D2) i utworzyć `licenses/rust-crates.txt` oraz `licenses/rust-std.html`. Weryfikacja: `--check` przechodzi; po zmianie wersji jednego pakietu w kopii not kończy się błędem z poleceniem odświeżenia; po usunięciu MPL-2.0 z listy kończy się błędem z nazwą `option-ext`; pakiet bez pliku licencji (np. `iced_core`) ma w notach autora i adres źródeł.
- [ ] 1.2 Dodać `licenses/hamlib-libusb.txt` i `licenses/winpthreads.txt` z tekstami ze źródeł projektów (design D1). Weryfikacja: tekst LGPL 2.1 zgodny z `COPYING.LIB` z Hamlib 4.7.2, nota `winpthreads` zgodna z plikiem ze źródeł mingw-w64, a oba pliki podają adresy źródeł.
- [ ] 1.3 Dodać do `ci.yml` osobne zadanie z `cargo-about` 0.9.3 i `scripts/update-licenses.sh --check` oraz opisać w `README.md`, kiedy i jak odświeżać noty. Weryfikacja: polecenia z tego zadania uruchomione lokalnie przechodzą, a po wykonaniu opisu z README `git status` nie pokazuje zmian w `licenses`.

## 2. Paczki

- [ ] 2.1 Dodać `scripts/check-licenses.sh` i dołączyć `LICENSE` oraz `licenses` do `OxiLog.app`, AppImage i `.msi` (design D3). Weryfikacja: `cargo packager --release -p oxilog-app` na macOS daje komplet w `Contents/Resources/LICENSES`, `codesign --verify --deep --strict` przechodzi, a skrypt kończy się błędem z nazwą pliku po jego usunięciu i po zmianie treści w kopii paczki.
- [ ] 2.2 W `build.yml` skopiować licencje do `.zip` i uruchomić `check-licenses.sh` dla trzech paczek; zaktualizować w `README.md` opis paczek, „Licencję Hamlib” i tabelę artefaktów. Weryfikacja: polecenie dla macOS przechodzi lokalnie na paczce z zadania 2.1, a opis w README zgadza się z tabelą z design D3.

## 3. Sprawdzenie całości

- [ ] 3.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-third-party-licenses --strict`. Weryfikacja: wszystkie trzy przechodzą.
- [ ] 3.2 Po wysłaniu kodu na `dev` przez użytkownika sprawdzić przebiegi „CI” i „Build”. Weryfikacja: oba są zielone, a pobrane artefakty macOS, Windows i Linux mają w `LICENSES` tekst GPL i wszystkie pliki z `licenses`.
