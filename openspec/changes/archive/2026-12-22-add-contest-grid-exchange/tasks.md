# Tasks

## 1. Definicja i wymiana

- [x] 1.1 Dodać `Check::Grid` i `Adif::Grid` w `crates/core/src/contest.rs` (design D1, D2) i pole `grid` w `ExchangeRecord`. Weryfikacja: testy obejmują `jo90ab` → `JO90AB`, lokatory z 4, 6 i 8 znakami, odrzucenie `JO`, `JO9O` i pustej wartości, `adif: Some(Grid)` bez `check` oraz odczyt grupy „015 JO90AB” z definicji z numerem i lokatorem; dotychczasowe testy zawodów przechodzą.
- [x] 1.2 Opisać `Grid` w `docs/contest-definitions.md`: tabela `check`, opis `adif`, przykład wymiany z numerem i lokatorem, zdanie o mnożniku z pełnego lokatora i o osobnym poprawianiu lokatora w Edycji QSO. Weryfikacja: definicja z przykładu z dokumentu wczytuje się bez błędu.

## 2. Zapis QSO

- [x] 2.1 Przepisać odebrany lokator do QSO w `submit_qso` (design D3). Weryfikacja: testy programu na scenariuszach „Odebrany lokator” (kolumny `srx`, `srx_string` i `grid` oraz JO62 w VUCC), „Lokator wpisany przed wejściem w zawody” i „Litera O zamiast zera” (brak zapisu, komunikat ze składnikiem i wpis ERROR w Dzienniku) oraz test, że zawody bez lokatora w wymianie nie zmieniają `grid`.
- [x] 2.2 Sprawdzić, że Edycja QSO nie zmienia lokatora po zmianie tekstu wymiany. Weryfikacja: test scenariusza „Poprawka lokatora w tekście wymiany”.

## 3. Sprawdzenie całości

- [x] 3.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-contest-grid-exchange --strict`. Weryfikacja: wszystkie trzy przechodzą.
