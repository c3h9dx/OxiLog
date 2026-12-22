# Tasks

## 1. Wspólna lista emisji (D1, D2, D5)

- [ ] 1.1 W `crates/core/src/band.rs` dodać katalog `MODES` i emisje domyślne. Weryfikacja: test: nazwy bez powtórzeń, wielkimi literami, każda ma grupę, grupy idą po kolei CW, fonia, cyfrowe, a domyślne należą do katalogu.
- [ ] 1.2 W `settings.rs` dodać `modes` i metodę zwracającą zaznaczone emisje w kolejności katalogu. Weryfikacja: testy: brak pola w pliku daje domyślne, zapis i odczyt zachowują wybór (także pusty), nieznana nazwa jest pomijana i nie psuje odczytu pozostałych ustawień.
- [ ] 1.3 Karta Emisje: `SettingsTab`, komunikat przełączenia emisji, widok w `ui.rs` z zawijaniem rzędu kart, teksty w `pl.ftl` i `en.ftl`. Weryfikacja: testy na `App`: zaznaczenie i odznaczenie bez otwartego logu, „QSO w odznaczonej emisji”; karta rysuje się po polsku i angielsku; test zgodności kluczy tłumaczeń przechodzi.
- [ ] 1.4 README: opis karty Emisje i miejsca, w którym lista działa. Weryfikacja: nazwy i emisje domyślne zgodne z programem.

## 2. Filtr Band Mapy (D2, D3)

- [ ] 2.1 W `bandmap.rs` dodać `mode_filter` w `BandMapSettings`, pozycje listy i funkcję dopasowania spotu do filtra. Weryfikacja: testy: grupy i pojedyncze emisje, JT9 w Cyfrowych przy odznaczonym JT9, SSB z USB i LSB w obie strony, spot bez emisji przy każdej pozycji, wartość spoza listy działa jak wszystkie emisje; ustawienia bez pola wczytują się bez filtra, a zapisany wybór wraca po odczycie.
- [ ] 2.2 Użyć filtra w `visible_spots`, bez zmian w `shown_spots`. Weryfikacja: istniejące testy Band Mapy przechodzą; nowe: „Pojedyncza emisja”, „Grupa emisji”, „Powrót do wszystkich emisji”, starszy spot w tej samej emisji nie wraca przy włączonym filtrze.

## 3. Lista w oknie Band Map (D4)

- [ ] 3.1 Lista wyboru nad skalą w `band_map_window`, komunikat zmiany filtra w `app.rs`, teksty w `pl.ftl` i `en.ftl`. Weryfikacja: testy na `App`: zmiana filtra nie zmienia New QSO, `app.spots` ani nie wysyła polecenia do radia; „Czyszczenie przy włączonym filtrze”; „Odznaczenie wybranej emisji”; wybór zostaje po zmianie pasma; komunikat z otwarcia listy zamyka menu podręczne; okno rysuje się po polsku i angielsku.
- [ ] 3.2 README, część „DX Cluster”: akapit o filtrze emisji, spotach bez emisji i o tym, że czyszczenie obejmuje też spoty ukryte przez filtr. Weryfikacja: nazwy pozycji w README zgodne z `pl.ftl`.

## 4. Sprawdzenie całości

- [ ] 4.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-bandmap-mode-filter --strict` bez błędów.
- [ ] 4.2 Ręcznie w programie z połączonym clusterem, w trybie jednookienkowym i wielookienkowym: zmiana listy na karcie Emisje widoczna od razu na Band Mapie, wybór grupy i pojedynczej emisji, wąskie okno Band Map i wąskie okno Ustawień, kliknięcie w listę przy otwartym menu podręcznym, wybór zachowany po ponownym uruchomieniu. Weryfikacja: wynik potwierdzony przez operatora.
