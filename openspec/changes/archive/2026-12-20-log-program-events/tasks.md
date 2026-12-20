# Tasks

## 1. Połączenia

- [x] 1.1 Dodać wpisy o stanie połączeń z DX Clusterem w `on_cluster` (łączenie, połączono, utrata, rozłączenie przez operatora, brak znaku do logowania). Sprawdzić testem ze zdarzeniami stanu takimi, jakie wysyła zadanie clustera (samo zadanie ma osobne testy na lokalnym serwerze), kolejność wpisów i brak wpisów przy kolejnych nieudanych próbach.
- [x] 1.2 Dodać wpisy o radiu (połączono, utrata, nieudane pierwsze połączenie, odrzucone CW, wyłączenie) i WSJT-X (nasłuch, błąd gniazda, wyłączenie). Sprawdzić testami, w tym jeden WARN przy wielu nieudanych próbach połączenia z rigctld i ERROR z portem przy zajętym porcie WSJT-X.

## 2. Praca programu

- [x] 2.1 Dodać wpisy o zmianie trybu pracy (z zawodami i profilem), nieudanym przywróceniu sesji zawodów, zmianie aktywnego profilu i operatora sesji. Sprawdzić w testach integracyjnych wejścia i wyjścia z zawodów oraz wyboru profilu i operatora.
- [x] 2.2 Dodać wpis INFO przy starcie (wersja, katalog danych, tryb pracy) i przy zamknięciu programu oraz hak paniki z wpisem ERROR. Sprawdzić testem wpis startowy i wpis z paniki w wątku testowym.
- [x] 2.3 Potwierdzić testem, że otwarcie i zamknięcie logu, import ADIF i błąd zapisu ustawień mają wpisy w Dzienniku.

## 3. Dokumentacja i weryfikacja

- [x] 3.1 Opisać w README (sekcja Dziennik programu) źródła i rodzaje wpisów, z przykładami zgodnymi z testami.
- [x] 3.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate log-program-events --strict`.
