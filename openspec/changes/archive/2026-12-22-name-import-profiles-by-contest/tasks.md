# Tasks

## 1. Nazwa profilu

- [x] 1.1 Dodać `Catalog::names()` i `import_adif_named` oraz nadawanie nazwy według D2 w `store.rs`. Weryfikacja: testy rdzenia wszystkich scenariuszy obu wymagań i test, że identyfikator z dwóch definicji nie ma nazwy; w `auto_dopasowanie_po_14_polach` zmieniają się tylko oczekiwane nazwy.
- [x] 1.2 Przekazać nazwy z `contest_catalog` w `Request::ImportAdif` i uzupełnić podpowiedź Auto w `pl.ftl` i `en.ftl`. Weryfikacja: test na `App`, w którym import pliku z `CONTEST_ID` CQ-WW-CW tworzy profil „CQ WW DX CW”.
- [x] 1.3 Opisać nazwy w README, „Import i eksport ADIF”. Weryfikacja: opis zgodny ze scenariuszami.

## 2. Sprawdzenie całości

- [x] 2.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate name-import-profiles-by-contest --strict` bez błędów.
