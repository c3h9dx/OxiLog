# Tasks

## 1. CI

- [x] 1.1 Wysłać repozytorium na GitHub i uruchomić istniejący przebieg CI na macOS: budowanie, `cargo test --workspace`, `cargo clippy -- -D warnings` (dawne zadanie 2.3 zmiany `add-log-core`). Weryfikacja: przebieg CI kończy się sukcesem. Wynik: przebieg CI 50931063992 (commit `5820919`) zielony na macOS: budowanie, testy i clippy.
- [x] 1.2 Rozszerzyć CI o Windows i Linux (na Linuksie z bibliotekami systemowymi iced: winit, wgpu; D4) i dopisać wymagania tych systemów do `README.md` (dawne 11.3). Weryfikacja: przebieg CI kończy się sukcesem na trzech systemach. Wynik: przebieg CI 50931063992 zielony na `macos-latest`, `windows-latest` i `ubuntu-22.04`; wymagania systemów w `README.md`.

## 2. Sprawdzenie na Windows i Linuksie

- [ ] 2.1 Sprawdzić aplikację na Windows, Linux X11 i Linux Wayland według kryteriów z zadania 9.8 zmiany `add-log-core` (dawne 11.1). Weryfikacja: wynik każdego kryterium dla tych platform wpisany do `design.md` (Risks); ograniczenia Waylanda opisane według D2.
- [ ] 2.2 WSTRZYMANE do czasu obsługi dostępności w iced (D3). Sprawdzić czytnikiem NVDA na Windows i Orca na Linuksie pola wpisu QSO, zarządzanie Profilami QSO i okno operatora (dawne 11.2). Weryfikacja: czytnik odczytuje nazwy i wartości pól oraz przyciski; poprawki dostępności, jeśli były potrzebne, opisane w `design.md`.
- [ ] 2.3 Sprawdzić na Windows i Linuksie oba tryby okien: ramki dokowane (przeciąganie na krawędź, zmiana proporcji, zamknięcie i ponowne otwarcie) i osobne okna systemowe, pasek menu w oknie głównym ze skrótami (Ctrl+O, Ctrl+,), Ustawienia i Edycję QSO jako okna dialogowe oraz zapamiętanie układu ramek i okien (zmiana `switch-to-iced`). Weryfikacja: wynik każdego punktu wpisany do `design.md`.

## 3. Pakowanie i testy integracyjne

- [ ] 3.1 Rozszerzyć pakowanie (`cargo-packager`) o `.msi` (Windows) i AppImage (Linux) i opisać polecenia w `README.md` (dawne 11.4). Weryfikacja: każda paczka instaluje się i uruchamia na swoim systemie.
- [ ] 3.2 Powtórzyć z paczek na Windows i Linuksie test integracyjny z zadania 10.2 zmiany `add-log-core` (dawne 11.5). Weryfikacja: wszystkie kroki przechodzą na obu systemach, wynik zapisany w opisie przeglądu.

## 4. Budowanie programu w GitHub Actions

- [x] 4.1 Dodać `.github/workflows/build.yml`: wyzwalacz `push` na gałąź `dev`, `concurrency` z przerywaniem poprzedniego budowania (D5), macierz `macos-latest`, `windows-latest`, `ubuntu-22.04` z bibliotekami Linuksa z D4 (D6), `cargo build --release --locked -p oxilog-app` z `Swatinem/rust-cache`. Poprawić kod, jeśli nie kompiluje się na Windows albo Linuksie, bez zmiany wpisów w Dzienniku (D9). Weryfikacja: przebieg po wysłaniu kodu na `dev` kończy się sukcesem na trzech systemach. Wynik: przebieg Build 50931064197 (commit `5820919`) zielony na trzech systemach.
- [x] 4.2 Pakowanie i artefakty w `build.yml` (D7): `OxiLog.app` w `.tar.gz` (macOS), AppImage (Linux) i `.zip` z `oxilog.exe` (Windows), nazwa `oxilog-<wersja>-<krótki SHA>-<system>` z rozszerzeniem, wysyłka przez `actions/upload-artifact`. Weryfikacja: na stronie przebiegu są trzy artefakty o nazwach według D7; pobrana paczka macOS po zdjęciu kwarantanny uruchamia się na Macu z Apple Silicon (Windows i Linux sprawdzane w zadaniu 2.1). Wynik: przebieg Build 50931064197 ma artefakty `oxilog-0.1.0-5820919-macos-arm64`, `-windows-x64` i `-linux-x64`; paczka macOS po `xattr -cr` przechodzi `codesign --verify --deep --strict` i uruchamia się na M1 Pro (Metal), z pustym katalogiem domowym.
- [x] 4.3 Dopisać do `README.md` sekcję o pobieraniu zbudowanego programu: gdzie są artefakty (Actions → przebieg „Build” → Artifacts, wymaga zalogowania na GitHubie), co jest w każdym artefakcie, zdjęcie kwarantanny z `OxiLog.app` na macOS, SmartScreen na Windows, prawo uruchamiania AppImage, minimalna wersja glibc i sterownik grafiki na Linuksie (D8). Weryfikacja: kroki z `README.md` wykonane na macOS z pobranym artefaktem prowadzą do uruchomienia programu. Wynik: kroki z `README.md` (rozpakowanie `.tar.gz`, `xattr -cr`, uruchomienie) wykonane 2026-12-22 na macOS z artefaktem `oxilog-0.1.0-5820919-macos-arm64`; program wystartował.
