# Tasks

## 1. Dane Country Files

- [x] 1.1 Dodać pobieranie Big CTY z oficjalnego kanału, rozpoznanie odsyłacza wydania, odczyt `cty.csv` z ZIP i walidację. Sprawdzić testami odczyt poprawnego wydania, odrzucenie obcej domeny, uszkodzonego lub zbyt dużego archiwum oraz brak `cty.csv`.
- [x] 1.2 Podłączyć równoległe odświeżanie co 7 dni oraz dwie osobne kopie lokalne do istniejącej obsługi danych online. Sprawdzić testami zachowanie poprawnej kopii po błędzie, niezależność harmonogramów, wczytanie dotychczasowego `cty.json` i brak pobierania po wyłączeniu danych online.

## 2. Tryb pracy i informacja o źródle

- [x] 2.1 Udostępnić aktywną listę według `WorkMode` i podłączyć New QSO, Mapę, oznaczenia spotów, WSJT-X, Dyplomy, uzupełnianie braków i klasyfikację zawodów. Test integracyjny ma objąć OR4TN w obu trybach, zapis danych z użytej listy, brak zmiany wcześniej zapisanego QSO, zapis bez danych przy braku listy i zachowanie CTY podczas odświeżania Big CTY w Contest.
- [x] 2.2 W oknie DXCC dodać etykietę aktywnej listy i stan niedostępności w polskiej i angielskiej wersji. Sprawdzić zmianę etykiety wraz z wynikiem po przełączeniu trybu oraz zachowanie etykiety przy pustym znaku i braku rozpoznania.
- [x] 2.3 Rejestrować w `applog` jedno INFO z poprzednim i nowym źródłem, trybem oraz informacją o niedostępności, gdy dotyczy. Sprawdzić oba kierunki przełączenia, asynchroniczne wejście lub wyjście z sesji Contest oraz brak wpisu o zmianie źródła po pobraniu kolejnej wersji tej samej listy. Zweryfikować wpis w Dzienniku i na stderr.

## 3. Pomiar i dokumentacja

- [x] 3.1 Dodać pełną kopię Big CTY do danych testowych z informacją o wydaniu i licencji oraz test `porownanie_cty_big_cty`. Sprawdzić poleceniem `cargo test -p hlog-core --release porownanie_cty_big_cty -- --ignored --nocapture`, że wynik podaje medianę czasu 100 000 wyszukiwań, czas pojedynczego wyszukiwania i trafienia osobno dla obu list. Zestaw znaków, liczba operacji i warunki uruchomienia mają być takie same dla obu.
- [x] 3.2 Utworzyć `docs/zrodla-danych-dxcc.md` i dodać link w README. Opisać wybór listy w obu trybach, niezależne kopie i aktualizacje, działanie offline, komunikaty w oknie i Dzienniku, wpływ na zapisy QSO oraz pomiar. Sprawdzić, że przykłady i polecenie pomiaru odpowiadają dostarczonym testom.

## 4. Weryfikacja integracji

- [x] 4.1 Uruchomić `cargo test --workspace` i `openspec validate use-big-cty-in-standard --strict`. Na kopii logu sprawdzić przejście Standard → Contest → Standard z aktywnym oknem DXCC, zgodność rozpoznania z nowym QSO i istniejący limit opóźnienia okna dla logu 100 000 QSO.
