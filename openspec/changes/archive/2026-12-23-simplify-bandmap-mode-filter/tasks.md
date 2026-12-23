# Tasks

## 1. Filtr z grupami (D1–D3)

- [x] 1.1 `mode_fits` na grupach i stałe wartości filtra; `band_map_filter` bez karty Emisje i emisji zawodów; usunięte czyszczenie filtra w `show_mode` i `drop_unlisted_filter`. Weryfikacja: testy: każda emisja z katalogu i DIGI pasuje dokładnie do swojej grupy, spot bez emisji do każdej, dawna wartość `RTTY` w pliku daje wszystkie emisje i nie psuje innych ustawień, zapis i odczyt zachowuje każdy z czterech wyborów.
- [x] 1.2 Lista nad skalą z czterema pozycjami i nazwy w `pl.ftl` i `en.ftl`. Weryfikacja: testy na `App` scenariuszy wymagań „Lista emisji Band Mapy”, „Filtr emisji Band Mapy” i „Zasięg i trwałość filtra emisji”; okno rysuje się w obu językach; skok po stacjach pomija spoty spoza grupy.

## 2. Powiązania (D4, D5)

- [x] 2.1 `choose_contest_mode` ustawia grupę. Weryfikacja: testy scenariuszy wymagania „Emisja z New QSO w filtrze Band Mapy”; dotychczasowe testy filtra w zawodach poprawione do nowych reguł.
- [x] 2.2 Opis na karcie Emisje w obu językach. Weryfikacja: testy scenariuszy „Zaznaczenie emisji” i „Filtr Band Mapy bez zmian”.
- [x] 2.3 README: karta Emisje, filtr emisji Band Mapy i New QSO w trybie Contest; komentarze modułów. Weryfikacja: nie zostaje opis pojedynczych emisji na liście Band Mapy.

## 3. Sprawdzenie całości

- [x] 3.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate simplify-bandmap-mode-filter --strict` bez błędów.
- [x] 3.2 Ręcznie na kopii danych: każda z czterech pozycji ze spotami w CW, FT8, DIGI i SSB, wybór USB i RTTY w New QSO, start z plikiem ustawień z dawnym filtrem RTTY. Weryfikacja: opisany wynik każdego punktu.
