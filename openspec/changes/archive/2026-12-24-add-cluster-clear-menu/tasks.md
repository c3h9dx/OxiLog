# Zadania

## 1. Czyszczenie spotów

- [x] 1.1 Dodać `SpotList::clear()` w `crates/core/src/spot.rs` (D1). Weryfikacja: testy `oxilog-core`: lista jest pusta, następny spot ma numer większy od wszystkich poprzednich, granice pasm zostają, a ten sam spot dodany ponownie wraca na listę.
- [x] 1.2 Dodać komunikat czyszczenia i jego obsługę w `app.rs` (D2). Weryfikacja: testy na `App` scenariuszy „Czyszczenie przy włączonym filtrze”, „Inne okna po czyszczeniu”, „Odtworzenie listy przez sh/dx”, „Przewinięta lista” i „Czyszczenie spotów w oknie Cluster” (Band Mapa); po czyszczeniu `bandmap_hidden` i `spot_marks` są puste, a zaznaczenie skasowane. Istniejące testy czyszczenia Band Mapy przechodzą bez zmian oczekiwań.

## 2. Menu podręczne

- [x] 2.1 Uogólnić `HeaderArea` i `menu_place` (D3). Weryfikacja: istniejące testy menu kolumn i miejsca menu Band Mapy przechodzą bez zmian oczekiwań.
- [x] 2.2 Dodać menu nad tabelą spotów z poleceniem i warunkiem aktywności oraz teksty w `pl.ftl` i `en.ftl` (D3, D4). Weryfikacja: testy scenariuszy „Otwarcie menu na spocie”, „Nagłówek tabeli”, „Menu przy krawędzi tabeli”, „Wszystkie spoty ukryte filtrem” i „Brak spotów”; otwarcie menu nie zmienia przewinięcia tabeli; test zgodności kluczy tłumaczeń przechodzi.
- [x] 2.3 Dodać zamykanie menu (D5). Weryfikacja: testy w obu trybach okien: „Kliknięcie obok menu”, „Esc przy wpisanym znaku”, Esc w innym oknie nie zamyka menu, zamknięcie okna Cluster i logu zamyka menu.
- [x] 2.4 Opisać w `README.md`, w części „DX Cluster”, menu okna Cluster, skutek dla Band Mapy i DX-pedition oraz powrót spotów przez `sh/dx`; uzupełnić akapit „Czyszczenie Band Mapy” o ten wyjątek. Weryfikacja: nazwa polecenia zgodna z `pl.ftl`, a opis ze specyfikacją.

## 3. Sprawdzenie całości

- [x] 3.1 Sprawdzić ręcznie z połączonym clusterem, w obu trybach okien i obu motywach: otwarcie menu na wierszu i pustej tabeli, brak menu na nagłówku, menu przy krawędzi, kółko myszy przy otwartym menu, czyszczenie i `sh/dx`. Weryfikacja: menu nie jest ucięte, a po czyszczeniu tabela i Band Mapa są puste do następnych spotów.
- [x] 3.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-cluster-clear-menu --strict`. Weryfikacja: wszystkie trzy przechodzą.
