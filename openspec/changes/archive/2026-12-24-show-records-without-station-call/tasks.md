# Zadania

## 1. Rekordy bez znaku stacji

- [x] 1.1 Zmienić `Error::MissingStationCall` tak, żeby podawał numery wszystkich rekordów bez znaku stacji (D1). Weryfikacja: test w `crates/core/tests/import_profiles.rs` z polem brakującym i pustym w kilku rekordach; liczba QSO i profili bez zmian.
- [x] 1.2 Dodać problematyczne wpisy do `ImportStage::Failed`, przycisk w oknie importu, przyczynę w komentarzu i nową treść komunikatu w `pl.ftl` i `en.ftl` (D2–D4). Weryfikacja: testy scenariuszy „Kilka rekordów bez znaku stacji” (z wpisem ERROR w Dzienniku), „Rekordy bez znaku stacji”, „Powrót do komunikatu” i „Inny błąd importu” na prawdziwym widoku; testy tłumaczeń przechodzą.
- [x] 1.3 Opisać przycisk przy odmowie w `README.md`, w częściach o imporcie Auto i „Problematyczne wpisy”, razem z tym, co zrobić z takim plikiem. Weryfikacja: opis zgadza się z nazwami w programie.

## 2. Sprawdzenie całości

- [x] 2.1 Sprawdzić ręcznie w trybie Auto plik, od którego zaczęło się zgłoszenie. Weryfikacja: przycisk pokazuje wszystkie rekordy bez znaku stacji, a import ze wskazanym profilem je przyjmuje.
- [x] 2.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate show-records-without-station-call --strict`. Weryfikacja: wszystkie trzy przechodzą.
