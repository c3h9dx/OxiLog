# Zadania

## 1. Nazwy projektu i wydania

- [x] 1.1 Zmienić nazwy trzech pakietów Cargo, binariów, importów Rust, przykładów i testów oraz odświeżyć Cargo.lock. Sprawdzić nazwy pakietów i celów poleceniem `cargo metadata --no-deps` i zbudować je przez `cargo build --workspace --all-targets`.
- [x] 1.2 Zmienić nazwę produktu, identyfikator, adres repozytorium i polecenia pakowania. Sprawdzić, że konfiguracja tworzy pakiet OxiLog zawierający właściwy plik wykonywalny i ikonę.

## 2. Interfejs i integracje

- [x] 2.1 Zaktualizować menu, tytuły, komunikaty PL/EN i nazwę w oknie About. Dodać pełny URL pod wersją. W obu motywach sprawdzić widok 500 × 400 oraz pełną widoczność grafiki, nazwy, wersji i adresu.
- [x] 2.2 W eksporcie ADIF sprawdzić PROGRAMID i nagłówek tekstowy, w kliencie HTTP User-Agent, a w heartbeat WSJT-X wersję. Zaktualizować testy tych trzech wyjść i potwierdzić dokładną pisownię OxiLog.

## 3. Pliki i dane lokalne

- [x] 3.1 Przenieść konfigurację ścieżek do własnego katalogu OxiLog, usunąć importer HLog i zmienić projektowe zmienne środowiskowe. W izolowanym katalogu sprawdzić pierwszy start obok ustawień HLog, zapis ustawień OxiLog i ponowny odczyt. Sprawdzić wpis INFO o starcie z nową nazwą, wersją, katalogiem i trybem.
- [x] 3.2 Zaktualizować domyślną nazwę i filtry okien plików. Utworzyć `log.oxilog`, zapisać QSO, ponownie otworzyć plik z menu, jako ostatni log i przez argument CLI. Zweryfikować odczyt zapisanego QSO.

## 4. Dokumentacja i odbiór

- [x] 4.1 Zaktualizować bieżące instrukcje, przykłady, nazwy ścieżek i polecenia uruchomienia. Uzgodnić aktualne specyfikacje i aktywne plany, w szczególności wymaganie nazwy w `add-about-window`. Przejrzeć pozostałe trafienia `rg -i hlog` w źródłach, dokumentacji i konfiguracji.
- [x] 4.2 Uruchomić `cargo test --workspace`, sprawdzić start przez `cargo run -p oxilog-app` i wykonać ścisłą walidację OpenSpec zmiany.
