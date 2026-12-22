# Tasks

## 1. Licencja programu

- [x] 1.1 Dodać `license = "GPL-3.0-only"` do `[workspace.package]` i `license.workspace = true` w czterech pakietach (design D1). Weryfikacja: `cargo metadata --no-deps --locked` podaje `GPL-3.0-only` dla każdego z czterech pakietów, a `LICENSE` nadal jest identyczny z tekstem na gnu.org.
- [x] 1.2 Dodać w `README.md` sekcję „Licencja”: © 2026 Kamil Palkowski (SQ8KFH), GNU GPL wyłącznie w wersji 3, brak gwarancji, odsyłacz do `LICENSE`. Weryfikacja: sekcja zawiera wszystkie te informacje, odsyłacz wskazuje istniejący plik, a w README nie ma zapisu „lub nowsza” w odniesieniu do OxiLog.
- [x] 1.3 Dodać prawa autorskie i `about-license` do okna „O programie” (design D2). Weryfikacja: testy treści w obu językach, adresu linku i układu, w którym wszystkie wiersze mieszczą się w 500 × 400; okno obejrzane w uruchomionym programie w jasnym i ciemnym motywie.

## 2. Sprawdzenie całości

- [x] 2.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-gpl-license --strict`. Weryfikacja: wszystkie trzy przechodzą.
