# Tasks

## 1. CI

- [ ] 1.1 Wysłać repozytorium na GitHub i uruchomić istniejący przebieg CI na macOS: budowanie, `cargo test --workspace`, `cargo clippy -- -D warnings` (dawne zadanie 2.3 zmiany `add-log-core`). Weryfikacja: przebieg CI kończy się sukcesem.
- [ ] 1.2 Rozszerzyć CI o Windows i Linux (na Linuksie z bibliotekami systemowymi iced: winit, wgpu; D4) i dopisać wymagania tych systemów do `README.md` (dawne 11.3). Weryfikacja: przebieg CI kończy się sukcesem na trzech systemach.

## 2. Sprawdzenie na Windows i Linuksie

- [ ] 2.1 Sprawdzić aplikację na Windows, Linux X11 i Linux Wayland według kryteriów z zadania 9.8 zmiany `add-log-core` (dawne 11.1). Weryfikacja: wynik każdego kryterium dla tych platform wpisany do `design.md` (Risks); ograniczenia Waylanda opisane według D2.
- [ ] 2.2 WSTRZYMANE do czasu obsługi dostępności w iced (D3). Sprawdzić czytnikiem NVDA na Windows i Orca na Linuksie pola wpisu QSO, zarządzanie Profilami QSO i okno operatora (dawne 11.2). Weryfikacja: czytnik odczytuje nazwy i wartości pól oraz przyciski; poprawki dostępności, jeśli były potrzebne, opisane w `design.md`.
- [ ] 2.3 Sprawdzić na Windows i Linuksie oba tryby okien: ramki dokowane (przeciąganie na krawędź, zmiana proporcji, zamknięcie i ponowne otwarcie) i osobne okna systemowe, pasek menu w oknie głównym ze skrótami (Ctrl+O, Ctrl+,), Ustawienia i Edycję QSO jako okna dialogowe oraz zapamiętanie układu ramek i okien (zmiana `switch-to-iced`). Weryfikacja: wynik każdego punktu wpisany do `design.md`.

## 3. Pakowanie i testy integracyjne

- [ ] 3.1 Rozszerzyć pakowanie (`cargo-packager`) o `.msi` (Windows) i AppImage (Linux) i opisać polecenia w `README.md` (dawne 11.4). Weryfikacja: każda paczka instaluje się i uruchamia na swoim systemie.
- [ ] 3.2 Powtórzyć z paczek na Windows i Linuksie test integracyjny z zadania 10.2 zmiany `add-log-core` (dawne 11.5). Weryfikacja: wszystkie kroki przechodzą na obu systemach, wynik zapisany w opisie przeglądu.
