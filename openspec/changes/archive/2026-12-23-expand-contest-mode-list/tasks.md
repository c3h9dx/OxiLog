# Tasks

## 1. Lista emisji (D1–D3)

- [x] 1.1 W `band.rs` funkcja zwracająca emisje z katalogu, które spełniają podaną emisję. Weryfikacja: testy: SSB daje SSB, USB i LSB; PSK daje PSK31, PSK63 i PSK125; CW, RTTY i FT8 dają tylko siebie; wielkość liter bez znaczenia.
- [x] 1.2 `contest_modes` z rozwinięciem i bez powtórzeń. Weryfikacja: testy na `App` wszystkich scenariuszy wymagania „Lista emisji w układzie Contest”; dla każdej definicji z katalogu `contests/` każda pozycja listy przechodzi `allows_mode`; polecenie do radia przy wyborze USB z LSB; ramka błędu znika po wyborze pozycji z listy.
- [x] 1.3 README: lista emisji w New QSO w trybie Contest, z przykładem SSB, USB i LSB. Weryfikacja: opis zgodny ze specyfikacją.

## 2. Sprawdzenie całości

- [x] 2.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate expand-contest-mode-list --strict` bez błędów.
- [x] 2.2 Ręcznie na kopii danych: SP DX, wybór USB i LSB z listy, zapis QSO w USB; PGA-DIGI, wybór PSK31. Weryfikacja: opisany wynik każdego punktu.
