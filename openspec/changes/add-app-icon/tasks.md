# Tasks

## 1. Pliki ikony

- [x] 1.1 Dodać `assets/make-icons.sh`, wygenerować `assets/icon-256.png` i `assets/icon.ico`. Testem sprawdzić rozmiar i kanał alfa PNG oraz nagłówek ICO z wpisami 16, 32, 48 i 256 px.

## 2. Program

- [x] 2.1 Dodać moduł `icon.rs` z wbudowaną ikoną i ustawić ją w oknie głównym i oknach dodatkowych. Testem sprawdzić dekodowanie poprawnej ikony oraz wpis WARN i brak ikony przy uszkodzonych danych.
- [x] 2.2 Na macOS ustawić ikonę Docka przy starcie (`NSApplication.setApplicationIconImage`). Sprawdzić ręcznie po uruchomieniu `cargo run`.
- [x] 2.3 Dodać ikony do konfiguracji `cargo-packager` i `build.rs` z `winresource` dla Windows. Sprawdzić `cargo packager --release -p oxilog-app`: `OxiLog.app` zawiera ikonę (`Contents/Resources/*.icns`, `CFBundleIconFile` w `Info.plist`).

## 3. Dokumentacja i weryfikacja

- [x] 3.1 Opisać w README źródło ikony i odtwarzanie plików pochodnych skryptem.
- [x] 3.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-app-icon --strict`.
