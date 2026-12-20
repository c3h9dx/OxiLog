# Docelowa nazwa projektu OxiLog

## Uzasadnienie

HLog był nazwą roboczą. Operator powinien widzieć tę samą docelową nazwę w aplikacji, w plikach wymiany i w instrukcjach instalacji oraz móc odczytać adres projektu w oknie „O programie”.

## Zakres zmian

- Wprowadzić pisownię **OxiLog** w interfejsie PL/EN, dokumentacji, metadanych wydania i identyfikacji programu w integracjach.
- Wyświetlić pełny adres `https://github.com/c3h9dx/OxiLog` obok informacji o wydaniu w oknie „O programie”.
- **BREAKING** Zmienić nazwy binariów, pakietów Cargo i zmiennych środowiskowych projektu. Program będzie uruchamiany poleceniem `oxilog`.
- **BREAKING** Używać `.oxilog` dla nowych logów i katalogu `oxilog` dla danych aplikacji. Wersja deweloperska zaczyna z własnymi ustawieniami. Obsługa starych logów, aliasy i migracja danych HLog są poza zakresem.

## Funkcje

### Nowe funkcje

- `product-identity` — publiczna nazwa wydania, adres projektu, identyfikacja w eksportach, integracjach i lokalnych danych aplikacji.

### Zmieniane funkcje

- `log-storage` — domyślna nazwa pliku logu i scenariusze otwierania plików OxiLog.

## Wpływ

Zmiana obejmuje trzy pakiety Rust, konfigurację pakowania, zasoby UI, dokumentację i testy. Istniejące pliki użytkownika pozostają na dysku. Aktywna propozycja `add-about-window` zawiera nazwę roboczą i wymaga uzgodnienia z tą zmianą przy wdrożeniu.
