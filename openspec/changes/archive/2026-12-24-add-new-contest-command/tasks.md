# Zadania

## 1. Nowe zawody

- [x] 1.1 Dodać `new_only` do `ContestPicker`, `Command::NewContest` i jego obsługę, poprawić kolejność warunków w `toggle_contest` oraz ukryć listę profili i zmienić tytuł okna (D1, D2). Weryfikacja: testy scenariuszy wymagań „Nowy profil dla nowych zawodów” i „Jedno okno wyboru zawodów”, brak automatycznego wejścia przy pasującym profilu, brak definicji oraz wpisy INFO o definicjach i wejściu w zawody.
- [x] 1.2 Dodać wolny numer do proponowanej nazwy profilu (D4). Weryfikacja: test nazwy wolnej, zajętej i zajętej razem z numerem 2, w obu wersjach okna.
- [x] 1.3 Zachować profil, filtr i sortowanie sprzed pierwszych zawodów przy przejściu między zawodami (D3). Weryfikacja: testy scenariuszy „Drugie zawody i powrót” i „Okno Log po zmianie zawodów”; istniejące testy wejścia i wyjścia z zawodów przechodzą.

## 2. Menu i opis

- [x] 2.1 Dodać „Nowe zawody…” / „New contest…” do menu Contest na pasku i w menu macOS, z tekstami i tytułem okna w `pl.ftl` i `en.ftl`. Weryfikacja: test `menu_contest_i_pomoc` rozszerzony o miejsce pozycji i jej nieaktywność bez logu; testy tłumaczeń przechodzą.
- [x] 2.2 Opisać polecenie w `README.md`, w części o układzie Contest i o wyborze zawodów. Weryfikacja: opis zgadza się z nazwami w programie.

## 3. Sprawdzenie całości

- [x] 3.1 Sprawdzić ręcznie na kopii logu: rozpoczęcie zawodów z trybu Standard, drugich zawodów z trybu Contest i powrót do Standard, z menu macOS. Weryfikacja: profil, filtr i wynik zgadzają się ze specyfikacją.
- [x] 3.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-new-contest-command --strict`. Weryfikacja: wszystkie trzy przechodzą.
