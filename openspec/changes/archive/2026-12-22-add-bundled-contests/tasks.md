# Tasks

## 1. Odczyt definicji

- [x] 1.1 Dodać `Catalog::overlay` w `crates/core/src/contest.rs` (design D3). Weryfikacja: testy scenariuszy „Zmieniona definicja z paczki”, „Dodatkowe zawody”, „Błąd w pliku zastępującym” i „Powrót do definicji z paczki”; test sprawdza też, że żaden z katalogów nie dostaje nowych plików.
- [x] 1.2 Dodać w `crates/app/src/contest_app.rs` funkcje `user_dir()` i `package_dir_for(os, exe)` (design D1, D2) i zastąpić nimi `path()`, także w oknie „Zawody”. Weryfikacja: test ścieżki paczki dla macOS, Linuksa i Windows oraz test, że katalog użytkownika to `contests` w katalogu danych, poza `cache`.
- [x] 1.3 Dodać `load_catalog` z wpisami INFO i WARN i użyć jej przy starcie i w `toggle_contest` (design D4). Weryfikacja: testy trzech scenariuszy `app-log` („Definicja zastąpiona przez użytkownika”, „Pominięty plik definicji”, „Brak katalogu użytkownika”), test pustej listy bez obu katalogów i test, że wejście w Contest wczytuje plik dodany po starcie.
- [x] 1.4 Zaktualizować `README.md` (sekcja „Definicje zawodów”) i `contests/README.md`: definicje w paczce, nowe ścieżki katalogu użytkownika na trzech systemach, zastępowanie przez tę samą nazwę pliku, kopiowanie tylko zmienianych plików i jednorazowe przeniesienie z `cache/contests`. Weryfikacja: `cache/contests` występuje w obu plikach tylko w opisie przeniesienia, a polecenia dla macOS wykonane na katalogu tymczasowym kopiują i przenoszą pliki.

## 2. Paczki

- [x] 2.1 Dodać definicje do `resources` w `crates/app/Cargo.toml` i `packager-windows.toml` oraz do `appimage.files` w `packager-linux.toml` jako `usr/share/oxilog/contests` (design D5) i opisać położenie definicji w sekcji pakowania `README.md`. Weryfikacja: `cargo packager --release -p oxilog-app` na macOS daje `Contents/Resources/contests` z tymi samymi nazwami `*.ron` co repozytorium, a `codesign --verify --deep --strict` przechodzi.
- [x] 2.2 Przenieść licencje w AppImage do `usr/share/doc/oxilog/LICENSES` (design D6): `packager-linux.toml` z komentarzem i oba miejsca w `README.md` (opis AppImage i „Licencja Hamlib”). Weryfikacja: `usr/lib/oxilog` nie występuje już w `README.md` ani w `crates/app/packager-linux.toml`; obecność licencji w gotowym AppImage sprawdza krok z zadania 2.3.
- [x] 2.3 W `.github/workflows/build.yml` skopiować definicje do `.zip` dla Windows, dodać dla trzech systemów sprawdzenie listy plików (design D5), na Linuksie także obu licencji w `usr/share/doc/oxilog/LICENSES` (design D6), i dopisać definicje do tabeli artefaktów w `README.md`. Weryfikacja: polecenie sprawdzające dla macOS uruchomione lokalnie przechodzi na paczce z zadania 2.1 i kończy się błędem po usunięciu jednego pliku z jej kopii.

## 3. Sprawdzenie całości

- [x] 3.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-bundled-contests --strict`. Weryfikacja: wszystkie trzy przechodzą.
- [x] 3.2 Uruchomić `OxiLog.app` z zadania 2.1 z pustym katalogiem domowym, potem dodać zmieniony `sp-dx.ron` do katalogu użytkownika i ponownie wejść w Contest. Weryfikacja: najpierw sześć zawodów z paczki, potem zmieniony SP DX zamiast wersji z paczki, a wpisy INFO zgodne ze spec.
- [x] 3.3 Po wysłaniu kodu na `dev` przez użytkownika sprawdzić przebieg „Build”. Weryfikacja: przebieg jest zielony na trzech systemach, a pobrane artefakty macOS, Windows i Linux zawierają wszystkie definicje, a AppImage także licencje w `usr/share/doc/oxilog/LICENSES`. Wynik: przebieg Build 51026621628 (commit `6d5fe53`) zielony na trzech systemach; pobrane artefakty macOS, Windows i Linux mają po sześć definicji, a AppImage obie licencje.
