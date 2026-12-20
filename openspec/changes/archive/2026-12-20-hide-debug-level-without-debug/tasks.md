# Tasks

## 1. Filtr progu

- [x] 1.1 W `applog.rs` dodać funkcję zwracającą progi filtra: `Level::ALL` przy włączonym DEBUG, bez `Level::Debug` przy wyłączonym. W oknie Dziennik (`ui.rs`, `app_log_window`) użyć jej w `pick_list` zamiast `Level::ALL`. Dopisać test: bez DEBUG lista to INFO, WARN, ERROR; z DEBUG cztery progi; domyślny próg aplikacji (`app_log_level`) należy do listy w obu przypadkach. Weryfikacja: `cargo test --workspace` i `cargo clippy --workspace --all-targets -- -D warnings` przechodzą.
- [x] 1.2 Uruchomić program bez `--debug` i z `--debug`, otworzyć Okno → Dziennik i rozwinąć filtr. Weryfikacja: bez `--debug` brak pozycji DEBUG, wybrane INFO; z `--debug` jest DEBUG i jest wybrane.
