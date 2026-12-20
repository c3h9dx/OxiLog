# Tasks

## 1. Szerokość tabeli (log-view)

- [x] 1.1 Funkcja `column_widths(available)` w `table.rs` (D2). Weryfikacja: testy: szerokość mniejsza i równa sumie → `WIDTHS`; szerokość 2146 px → każda kolumna dwa razy szersza; dla kilku szerokości suma wyników jest dokładnie równa dostępnej szerokości.
- [x] 1.2 Tabela w `responsive`: szerokości kolumn nagłówka i wierszy z `column_widths`, z odjętym paskiem przewijania; przewijanie poziome tylko gdy okno węższe (D1, D3). Weryfikacja: ręcznie na paczce `HLog.app` w obu trybach okien scenariusze „Szerokie okno Log”, „Poszerzenie ramki” i „Wąskie okno”, dla Log i Last QSO; zrzuty ekranu w opisie przeglądu; test wydajności listy (100 000 QSO) nadal przechodzi; `cargo test --workspace` i `cargo clippy --workspace --all-targets -- -D warnings` bez błędów.
