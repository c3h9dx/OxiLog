# Zadania

## 1. Zapis z dziedziczeniem

- [x] 1.1 W `Logbook::save_logged_adif` usuwać z nadpisań pola stacji równe wartościom powiązanego profilu (porównanie według D1). Testy w `crates/core/tests/wsjtx_logging.rs`: wszystkie pola zgodne (brak nadpisań, wartości efektywne z profilu), jedno pole różne (tylko ono nadpisane), pole nieobecne w profilu, różna wielkość liter znaku, współrzędne z formatu ADIF, brak profilu (wszystkie pola zapisane). Poprawić istniejący test `bez_profilu_i_nadpisanie_danych_stacji`.

## 2. Ostrzeżenie

- [x] 2.1 Po zapisie QSO z WSJT-X z profilem i nadpisaniami dodawać wpis WARN ze źródłem `wsjtx` przez `applog::warn` (zmiana `add-app-log`) według D5. Treść ostrzeżenia składać w osobnej funkcji, testowanej bez wyjścia: jedno i kilka nadpisanych pól, pole nieobecne w profilu („brak”), brak ostrzeżenia bez nadpisań i bez profilu.

## 3. Dokumentacja

- [x] 3.1 Zaktualizować opis zapisu QSO w sekcji „WSJT-X” README: dziedziczenie pól zgodnych z profilem i ostrzeżenie WARN w dzienniku (konsola i okno Dziennik) przy nadpisaniu.
