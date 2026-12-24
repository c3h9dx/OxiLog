# Tasks

## 1. CI

- [x] 1.1 Wysłać repozytorium na GitHub i uruchomić istniejący przebieg CI na macOS: budowanie, `cargo test --workspace`, `cargo clippy -- -D warnings` (dawne zadanie 2.3 zmiany `add-log-core`). Weryfikacja: przebieg CI kończy się sukcesem. Wynik: przebieg CI 50931063992 (commit `5820919`) zielony na macOS: budowanie, testy i clippy.
- [x] 1.2 Rozszerzyć CI o Windows i Linux (na Linuksie z bibliotekami systemowymi iced: winit, wgpu; D4) i dopisać wymagania tych systemów do `README.md` (dawne 11.3). Weryfikacja: przebieg CI kończy się sukcesem na trzech systemach. Wynik: przebieg CI 50931063992 zielony na `macos-latest`, `windows-latest` i `ubuntu-22.04`; wymagania systemów w `README.md`.

## 2. Sprawdzenie na Windows i Linuksie

- [x] 2.1 Sprawdzić aplikację na Windows i Linux X11 według kryteriów z zadania 9.8 zmiany `add-log-core` (dawne 11.1). Wayland poza zakresem (D2). Weryfikacja: wynik każdego kryterium dla tych platform wpisany do `design.md` (Risks). Wynik: operator potwierdził wszystkie kryteria 2026-12-24.
- [x] 2.3 Sprawdzić na Windows i Linuksie oba tryby okien: ramki dokowane (przeciąganie na krawędź, zmiana proporcji, zamknięcie i ponowne otwarcie) i osobne okna systemowe, pasek menu w oknie głównym ze skrótami (Ctrl+O, Ctrl+,), Ustawienia i Edycję QSO jako okna dialogowe oraz zapamiętanie układu ramek i okien (zmiana `switch-to-iced`). Weryfikacja: wynik każdego punktu wpisany do `design.md`. Wynik: operator potwierdził wszystkie punkty 2026-12-24.
- [x] 2.4 Ukryć okno konsoli w wersji release na Windows (D10) i poprawić `README.md`. Weryfikacja: program z artefaktu Build uruchamia się na Windows bez okna konsoli, otwarcie linku i PDF nie pokazuje konsoli, a Pomoc → Dziennik ma wpisy. Wynik: operator potwierdził 2026-12-24 na artefakcie `oxilog-0.1.0-68d17dc-windows-x64` (przebieg Build 51596173179).
- [x] 2.5 Usunąć wygląd System na Windows i Linuksie, z domyślnym Jasnym (D11), i poprawić `README.md`. Weryfikacja: testy domyślnego wyglądu, zamiany zapisanego System i pozycji menu przechodzą w CI na trzech systemach; ręcznie na Windows i Linuksie menu ma tylko Jasny i Ciemny. Wynik: przebieg CI 51596173119 (commit `68d17dc`) zielony na trzech systemach, Windows i Linux potwierdził operator 2026-12-24 na artefaktach przebiegu Build 51596173179.

## 3. Testy integracyjne

- [x] 3.2 Powtórzyć z paczek na Windows i Linuksie test integracyjny z zadania 10.2 zmiany `add-log-core` (dawne 11.5). Weryfikacja: wszystkie kroki przechodzą na obu systemach, wynik zapisany w opisie przeglądu. Wynik: operator potwierdził 2026-12-24 wszystkie kroki na Windows i Linuksie.

## 4. Budowanie programu w GitHub Actions

- [x] 4.1 Dodać `.github/workflows/build.yml`: wyzwalacz `push` na gałąź `dev`, `concurrency` z przerywaniem poprzedniego budowania (D5), macierz `macos-latest`, `windows-latest`, `ubuntu-22.04` z bibliotekami Linuksa z D4 (D6), `cargo build --release --locked -p oxilog-app` z `Swatinem/rust-cache`. Poprawić kod, jeśli nie kompiluje się na Windows albo Linuksie, bez zmiany wpisów w Dzienniku (D9). Weryfikacja: przebieg po wysłaniu kodu na `dev` kończy się sukcesem na trzech systemach. Wynik: przebieg Build 50931064197 (commit `5820919`) zielony na trzech systemach.
- [x] 4.2 Pakowanie i artefakty w `build.yml` (D7): `OxiLog.app` w `.tar.gz` (macOS), AppImage (Linux) i `.zip` z `oxilog.exe` (Windows), nazwa `oxilog-<wersja>-<krótki SHA>-<system>` z rozszerzeniem, wysyłka przez `actions/upload-artifact`. Weryfikacja: na stronie przebiegu są trzy artefakty o nazwach według D7; pobrana paczka macOS po zdjęciu kwarantanny uruchamia się na Macu z Apple Silicon (Windows i Linux sprawdzane w zadaniu 2.1). Wynik: przebieg Build 50931064197 ma artefakty `oxilog-0.1.0-5820919-macos-arm64`, `-windows-x64` i `-linux-x64`; paczka macOS po `xattr -cr` przechodzi `codesign --verify --deep --strict` i uruchamia się na M1 Pro (Metal), z pustym katalogiem domowym.
- [x] 4.3 Dopisać do `README.md` sekcję o pobieraniu zbudowanego programu: gdzie są artefakty (Actions → przebieg „Build” → Artifacts, wymaga zalogowania na GitHubie), co jest w każdym artefakcie, zdjęcie kwarantanny z `OxiLog.app` na macOS, SmartScreen na Windows, prawo uruchamiania AppImage, minimalna wersja glibc i sterownik grafiki na Linuksie (D8). Weryfikacja: kroki z `README.md` wykonane na macOS z pobranym artefaktem prowadzą do uruchomienia programu. Wynik: kroki z `README.md` (rozpakowanie `.tar.gz`, `xattr -cr`, uruchomienie) wykonane 2026-12-22 na macOS z artefaktem `oxilog-0.1.0-5820919-macos-arm64`; program wystartował.

## Workflow follow-up

- Paczki `.msi` i AppImage (dawne zadanie 3.1) przeniesiono do zmiany `build-packages`.
