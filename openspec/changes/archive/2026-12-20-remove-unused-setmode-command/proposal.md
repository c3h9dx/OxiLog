# Propozycja: usunięcie nieużywanego polecenia `SetMode`

## Why

Kompilacja na Windows (i Linuksie) zgłasza ostrzeżenie `variant SetMode is never constructed` (`crates/app/src/state.rs`). Wariant `Command::SetMode` nie jest tworzony na żadnym systemie: tryb okien przełączają `Command::ToggleMode` (menu) i `Message::Mode` (Ustawienia). Na macOS ostrzeżenie jest wyciszone atrybutem `cfg_attr(target_os = "macos", allow(dead_code))`, więc widać je tylko na pozostałych systemach. Przy CI z `-D warnings` na Windows i Linuksie (zmiana `add-platforms`, zadanie 1.2) byłby to błąd kompilacji.

## What Changes

- Usunięcie wariantu `Command::SetMode` z `state.rs` razem z atrybutem wyciszającym i jego obsługi w `app.rs`.
- Bez zmian w działaniu programu: przełączanie trybu okien z menu i z Ustawień działa jak dotąd.
- Poza zakresem: ostrzeżenie `block v0.1.6` (future-incompat). Pochodzi z iced 0.14 (wgpu → `metal`, tylko macOS), nie da się go usunąć aktualizacją i zostaje bez zmian (decyzja użytkownika).

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

Brak. To porządek w kodzie bez zmiany wymagań.

## Impact

- `crates/app/src/state.rs`, `crates/app/src/app.rs`.
- Brak wpisów w Dzienniku: żadne działanie programu się nie zmienia.
