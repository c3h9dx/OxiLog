# hamlog

Program do logowania łączności krótkofalarskich na desktop. Na razie powstaje wersja na macOS. Windows i Linux dojdą później.

Plan prac i specyfikacje są w `openspec/` (zmiana `openspec/changes/add-log-core`).

## Wymagania

- macOS na Apple Silicon albo Intel.
- Rust 1.95 lub nowszy (`rustup update stable`).
- Narzędzia Xcode do kompilacji (`xcode-select --install`).

## Struktura

| Katalog | Pakiet | Zawartość |
|---|---|---|
| `crates/core` | `hamlog-core` | rdzeń: domena, dostęp do danych (sqlx), migracje, reguły; bez zależności od UI |
| `crates/app` | `hamlog-app` (program `hamlog`) | aplikacja desktopowa (eframe/egui) |

## Budowanie i uruchamianie

```bash
cargo build --workspace            # budowanie
cargo run -p hamlog-app            # uruchomienie aplikacji (wersja debug)
cargo run -p hamlog-app --release  # uruchomienie wersji zoptymalizowanej
```

Do oceny wydajności i zużycia procesora używaj wersji `--release`. Wersja debug interfejsu egui jest kilkanaście razy wolniejsza.

## Pakowanie (macOS)

```bash
cargo install cargo-packager --locked   # jednorazowo
cargo packager --release -p hamlog-app  # tworzy target/release/hamlog.app
```

Konfiguracja paczki jest w `crates/app/Cargo.toml` (`[package.metadata.packager]`). Tylko w paczce `.app` menu aplikacji ma nazwę programu.

## Testy i kontrola jakości

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Te same polecenia wykonuje CI (`.github/workflows/ci.yml`).
