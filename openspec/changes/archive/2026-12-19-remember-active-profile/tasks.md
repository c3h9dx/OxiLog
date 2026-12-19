# Tasks

## 1. Zapamiętanie i przywrócenie profilu

- [x] 1.1 Pole `Settings.last_profiles` (D1) i zapis przy zmianie aktywnego profilu (D2). Weryfikacja: test scenariusza „Plik z wcześniejszej wersji” (stary `settings.ron` bez pola); test zapisu i odczytu pola; test stanu: wybór profilu ustawia wpis, usunięcie aktywnego profilu usuwa wpis.
- [x] 1.2 Aktywacja po otwarciu logu (D3, D4). Weryfikacja: testy stanu scenariuszy „Start programu z ostatnim profilem”, „Osobny profil dla każdego logu”, „Usunięty profil”; log otwierany pierwszy raz bez aktywnego profilu; w trybie multi-op wybór operatora nadal wymagany.

## 2. Sprawdzenie całości

- [x] 2.1 README: zapamiętany profil i opis pliku ustawień (położenie, ręczna edycja, uszkodzony plik daje ustawienia domyślne). Sprawdzenie na paczce `HLog.app` w izolowanym katalogu domowym: wybór profilu, ponowne uruchomienie, profil aktywny; scenariusz „Ręczna zmiana ustawienia”; scenariusz „Różne profile w dwóch kopiach” z dwoma katalogami domowymi. Weryfikacja: wyniki w opisie przeglądu; `cargo test --workspace` i `cargo clippy --workspace --all-targets -- -D warnings` bez błędów.
