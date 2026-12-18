# HLog

Program do logowania łączności krótkofalarskich na desktop. Na razie powstaje wersja na macOS. Windows i Linux dojdą później.

Plan prac i specyfikacje są w `openspec/` (zmiana `openspec/changes/add-log-core`).

## Wymagania

- macOS na Apple Silicon albo Intel.
- Rust 1.95 lub nowszy (`rustup update stable`).
- Narzędzia Xcode do kompilacji (`xcode-select --install`).

## Struktura

| Katalog | Pakiet | Zawartość |
|---|---|---|
| `crates/core` | `hlog-core` | rdzeń: domena, dostęp do danych (sqlx), migracje, reguły; bez zależności od UI |
| `crates/app` | `hlog-app` (program `hlog`) | aplikacja desktopowa (iced) |

## Budowanie i uruchamianie

```bash
cargo build --workspace            # budowanie
cargo run -p hlog-app            # uruchomienie aplikacji (wersja debug)
cargo run -p hlog-app --release  # uruchomienie wersji zoptymalizowanej
```

Do oceny wydajności i zużycia procesora używaj wersji `--release`. Wersja debug interfejsu jest wielokrotnie wolniejsza.

Na macOS pasek menu jest w menu systemowym. Na Windows i Linuksie program ma pasek menu w oknie głównym. Na macOS można go włączyć do testów zmienną `HLOG_MENU_BAR=1`.

## Ustawienia

Ustawienia programu (język, tryb okien, układ ramek i okien, ostatni log) są w pliku `settings.ron` w katalogu danych programu:

- macOS: `~/Library/Application Support/hlog/settings.ron`
- Linux: `~/.local/share/hlog/settings.ron`
- Windows: `%APPDATA%\hlog\settings.ron`

Przy pierwszym uruchomieniu, gdy tego pliku nie ma, program przejmuje ustawienia z wcześniejszej wersji (`app.ron` w tym samym katalogu, na Windows w `data\app.ron`). Nie przejmuje układu podokien trybu jednookienkowego, bo ten tryb ma teraz ramki. Pliku `app.ron` nie zmienia.

## Dostępność

Wersja na iced nie obsługuje jeszcze czytników ekranu (VoiceOver, NVDA, Orca). Obsługa wróci, gdy będzie ją miała biblioteka iced.

## Pakowanie (macOS)

```bash
cargo install cargo-packager --locked   # jednorazowo
cargo packager --release -p hlog-app  # tworzy target/release/HLog.app
```

Konfiguracja paczki jest w `crates/app/Cargo.toml` (`[package.metadata.packager]`). Tylko w paczce `.app` menu aplikacji ma nazwę programu (HLog).

Przy ręcznej podmianie pliku programu w gotowej paczce najpierw usuń stary plik (`rm`), potem skopiuj nowy. Nadpisanie pliku w miejscu kończy się przy starcie zabiciem procesu przez macOS (`Killed: 9`), bo system pamięta podpis starego pliku.

## Testy i kontrola jakości

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Te same polecenia wykonuje CI (`.github/workflows/ci.yml`).
