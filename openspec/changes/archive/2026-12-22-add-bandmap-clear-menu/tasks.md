# Tasks

## 1. Czyszczenie spotów (D1–D3)

- [x] 1.1 W `bandmap.rs` wydzielić `shown_spots` (najnowszy na pasmo, znak i emisję, potem bez ukrytych) i użyć jej w `visible_spots`; dodać `bandmap_hidden` w `App` i usuwanie z niego numerów spoza listy w `refresh_spot_marks`. Weryfikacja: istniejący test `jeden_podpis_na_stacje_i_emisje` przechodzi; nowe testy: „Nowy spot wyczyszczonej stacji”, „Ten sam spot z drugiego serwera”, „Starszy spot po czyszczeniu”, zbiór ukrytych pusty po wygaśnięciu spotów.
- [x] 1.2 Komunikaty obu poleceń i ich obsługa w `app.rs` oraz funkcje mówiące, czy polecenie jest aktywne. Weryfikacja: testy na `App`: „Stare i nowe spoty”, „Spot starzeje się po czyszczeniu”, „Czyszczenie na dwóch pasmach”, „Brak spotów do wyczyszczenia”, „Okno Cluster po czyszczeniu” (`app.spots` bez zmian); spot starszy niż 15 minut poza widocznym zakresem też znika.

## 2. Menu podręczne (D4, D5)

- [x] 2.1 Prawy przycisk na płótnie, funkcja miejsca menu i warstwa z menu w `band_map_window`, wspólny styl ramki z `menu_dropdown`, teksty w `pl.ftl` i `en.ftl`. Weryfikacja: testy funkcji miejsca (środek, prawy dolny róg, okno węższe niż menu); test, że otwarcie menu nie zmienia New QSO ani nie wysyła polecenia do radia; test zgodności kluczy tłumaczeń przechodzi.
- [x] 2.2 Zamykanie: wybór polecenia, kliknięcie poza menu, Esc w oknie z Band Mapą, zamknięcie okna lub logu, brak skali. Weryfikacja: testy na `App` w obu trybach okien, w tym „Esc przy wpisanym znaku” (znak zostaje w New QSO, następny Esc działa jak dotąd) i Esc w oknie głównym, które nie zamyka menu w osobnym oknie Band Map.
- [x] 2.3 README, część „DX Cluster”: akapit o menu Band Mapy, obu poleceniach, o tym, że Cluster zachowuje spoty, i kiedy stacja wraca na skalę. Weryfikacja: nazwy poleceń w README zgodne z `pl.ftl`.

## 3. Sprawdzenie całości

- [x] 3.1 `cargo test --workspace` i `cargo clippy --workspace --all-targets -- -D warnings` bez błędów.
- [x] 3.2 Ręcznie w programie z połączonym clusterem, w trybie jednookienkowym i wielookienkowym: „Otwarcie menu”, „Menu przy krawędzi okna”, „Kliknięcie poza menu”, oba polecenia, kółko myszy przy otwartym menu, motyw jasny i ciemny. Weryfikacja: wynik i zrzut ekranu w opisie przeglądu.
