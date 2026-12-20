# Tasks

## 1. Usunięcie `SetMode`

- [x] 1.1 Usunąć wariant `Command::SetMode(WindowMode)` z `crates/app/src/state.rs` razem z atrybutem `#[cfg_attr(target_os = "macos", allow(dead_code))]` i gałąź `Command::SetMode(mode) => self.set_mode(mode)` z `crates/app/src/app.rs`. Weryfikacja: `grep -rn "SetMode" crates/` nic nie znajduje; `cargo build -p oxilog-app` bez ostrzeżeń kodu OxiLog; `cargo test --workspace` i `cargo clippy --workspace --all-targets -- -D warnings` przechodzą.
- [x] 1.2 Zbudować program na Windows (lokalnie albo przebieg „Build” z `add-platforms`). Weryfikacja: kompilacja `oxilog-app` nie zgłasza ostrzeżenia o `SetMode` (ostrzeżenie `block v0.1.6` dotyczy tylko macOS i jest poza zakresem).
