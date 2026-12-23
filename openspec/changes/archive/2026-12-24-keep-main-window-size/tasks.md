# Zadania

## 1. Granice ramek

- [x] 1.1 Dodać `Dock::fit` (D1). Weryfikacja: testy drzew: „Miejsce kosztem sąsiada” w poziomie i w pionie, „Wystarczające miejsce” z identycznym wynikiem, „Brak miejsca”, Mapa w zagnieżdżonych podziałach, układ bez Mapy, ponowne wywołanie bez zmian i inne ramki nie mniejsze niż 120 px.
- [x] 1.2 Wywołać dopasowanie po upuszczeniu i po przebudowie ramek (D2). Weryfikacja: testy aplikacji dla upuszczenia, otwarcia i zamknięcia ramki, nieznanego jeszcze `grid_size` i zmiany trybu pracy; zmiana rozmiaru okna nie przesuwa granic, a istniejące testy układów przechodzą.

## 2. Rozmiar okna głównego

- [x] 2.1 Ograniczyć minimum okna do rozmiaru z chwili zmiany układu i ustawiać `MAIN_MIN` na czas przywracania rozmiaru (D3). Weryfikacja: testy „Upuszczenie ramki obok Mapy”, „Otwarcie Mapy w ciasnym układzie”, „Zmiana trybu pracy”, „Zmniejszanie okna głównego” i „Zmniejszanie okna z małą Mapą” sprawdzają, że żadne minimum nie przekracza rozmiaru okna, także ułamkowego.

## 3. Napisy na mapie

- [x] 3.1 Pokazywać tylko napisy, które się mieszczą (D4). Weryfikacja: testy „Miejsce na jeden napis”, „Brak miejsca na napisy”, „Powiększenie mapy” oraz mapy 300 × 150 px z najdłuższymi napisami pl/en, na której azymut jest widoczny.

## 4. Sprawdzenie całości

- [x] 4.1 Sprawdzić ręcznie w trybie jednookienkowym na kopii z osobnym katalogiem danych: przestawianie ramek wokół Mapy w małym oknie, otwieranie i zamykanie z menu, tryby Standard i Contest z różnymi rozmiarami okna, ręczne zmniejszanie okna i ponowne uruchomienie. Weryfikacja: okno główne nie rośnie w żadnym z tych kroków, a przeciąganie jego krawędzi nie migocze.
- [x] 4.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate keep-main-window-size --strict`. Weryfikacja: wszystkie trzy przechodzą.
