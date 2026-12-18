# Tasks

## 1. Lista krajów i kraj ze znaku (dxcc-data)

- [x] 1.1 Parser `cty.csv` w rdzeniu (prefiksy, znaki dokładne, strefy, kontynent, współrzędne w nawiasach) i odrzucanie pliku z mniej niż 300 krajami (D1). Wzorcowy `cty.csv` (pobrany za zgodą użytkownika, z notą licencji MIT w `testdata/cty.LICENSE.txt`); wpis o źródle i licencji w README. Weryfikacja: testy na wycinku pliku i na pełnym pliku wzorcowym: liczba krajów, wpis Niemiec (230, EU, CQ 14, ITU 28), nadpisania stref dla prefiksu.
- [x] 1.2 Wyszukiwanie kraju ze znaku: znaki dokładne, najdłuższy prefiks, ukośniki i przyrostki (D2). Weryfikacja: testy scenariuszy „Zwykły znak”, „Znak wyjątkowy”, „Praca z zagranicy”, „Praca terenowa”, „Stacja morska” oraz `SP9ABC/DL`, `SP9ABC/9`, `KH6/W1ABC/P`; pomiar: 100 000 wyszukiwań poniżej 0,1 s w wersji release.
- [x] 1.3 Zbiór `cty` w usłudze `online` (odstęp 7 dni) i informacja „lista krajów niedostępna”. Weryfikacja: test harmonogramu zbioru; ręcznie scenariusz „Pierwsze uruchomienie bez sieci” z `HOME` w katalogu tymczasowym.

## 2. DXCC i potwierdzenia w QSO (dxcc-data, qsl-confirmations)

- [x] 2.1 Migracja `0004_dxcc_qsl.sql` z indeksami, pola DXCC w `NewQso`, `QsoEdit` i rekordzie QSO, zapis kraju przy zapisie QSO (D3). Weryfikacja: testy rdzenia: scenariusz „Zapis QSO”, QSO bez listy krajów zapisuje się bez DXCC, migracja starego logu.
- [x] 2.2 Przeliczenie DXCC paczkami, z raportem uzupełnionych i nieprzypisanych QSO, w menu Log. Weryfikacja: testy scenariuszy „Stary log” i „Poprawka strefy” (QSO z ręcznym DXCC nietknięte).
- [x] 2.3 Pola DXCC i potwierdzeń (otrzymane, data) w Edycji QSO; nowe QSO bez potwierdzeń; tłumaczenia pl i en. Weryfikacja: testy rdzenia „Nowe QSO” i „Otrzymana karta QSL” (data bieżąca, gdy pusta); ręcznie edycja w obu trybach okien.
- [x] 2.4 Wspólny moduł `hlog_core::adif` (odczyt według D1 `add-adif-exchange`) i import potwierdzeń LoTW i eQSL z dopasowaniem ±30 min i raportem (D5). Weryfikacja: testy: scenariusze „Import raportu LoTW”, „Rekord bez pasującego QSO”, „Plik innego rodzaju”, rekord już potwierdzony, wybór najbliższego z dwóch kandydatów, długości pól w UTF-8; pomiar importu 20 000 rekordów na logu 100 000 QSO (wynik w opisie przeglądu).

## 3. Stan DXCC i okno DXCC (dxcc-window)

- [x] 3.1 Grupy emisji i zestawienie zrobione/potwierdzone w rdzeniu, struktura w pamięci aplikacji z aktualizacją przyrostową i funkcją nowości (D4). Weryfikacja: testy: „FT8 jako cyfrowe”, „Kraj zrobiony i potwierdzony”, „Włączenie eQSL”, „Nowe pasmo”, „Zapis QSO z nowym krajem” (aktualizacja przyrostowa daje ten sam wynik co pełna przebudowa); pomiar budowy dla 100 000 QSO poniżej 0,5 s w wersji release.
- [x] 3.2 Okno `WindowKind::Dxcc` w menu Okno (także natywnym menu macOS): kraj i strefy, tabela pasm × grup emisji, wyróżnienie nowości, referencje SOTA/POTA/WWFF/IOTA, przełącznik eQSL zapamiętany lokalnie (D6). Weryfikacja: test kluczy tłumaczeń; ręcznie w obu trybach okien scenariusze „Otwarcie okna DXCC”, „Wpisanie znaku”, „Nowy szczyt SOTA”.

## 4. Nowości w Clusterze i na Band Mapie, Mapa (dx-cluster, band-map, map-view)

- [x] 4.1 Oznaczenia nowości spotów (D4): stopnie czerwony i pomarańczowy dla kraju, kraju na paśmie, kraju w grupie emisji na paśmie i szczytu SOTA. Liczone przy dodaniu spotu i dla całej listy po zmianie zestawienia. Weryfikacja: testy funkcji `spot_marks`: scenariusze „Spot nowego kraju”, „Kraj zrobiony, niepotwierdzony”, „Nowa emisja na paśmie”, „Oznaczenie po zapisie QSO”, „Nowy szczyt SOTA”, „Brak listy krajów”; spot bez emisji i bez SOTA bez tych oznaczeń.
- [x] 4.2 Wyróżnienia w oknie Cluster (wiersz, komórki pasma, emisji i SOTA) i kolor podpisów na Band Mapie (D7). Weryfikacja: ręcznie na udawanym serwerze clustera, w jasnym i ciemnym motywie, scenariusze z 4.1 oraz „Nowy kraj na skali” i „Pasmo zrobione, niepotwierdzone”; zaznaczony spot zachowuje kolory komórek.
- [x] 4.3 Mapa i New QSO: pozycja korespondenta ze środka kraju DXCC oznaczona „≈” w napisie na mapie i w azymucie New QSO. Weryfikacja: test wyboru pozycji (lokator ma pierwszeństwo, potem kraj, potem brak) i oznaczenia przybliżenia; ręcznie scenariusz „Pozycja z kraju DXCC”.
- [x] 4.4 Sprawdzenie całości na paczce `HLog.app` z logiem testowym 100 000 QSO: okno DXCC przy wpisywaniu znaku, import raportu LoTW (plik od użytkownika albo wygenerowany), bezczynność procesora. README: źródło listy krajów, import potwierdzeń. Weryfikacja: wyniki w opisie przeglądu; `cargo test --workspace` i `cargo clippy --workspace --all-targets -- -D warnings` bez błędów.

## Workflow follow-up

- Kolejność (decyzja użytkownika 2026-12-18): najpierw `add-space-weather` (usługa `online`), potem ta zmiana.

- Wymaga zarchiwizowanych `rework-map-window`, `add-space-weather`, `add-dx-cluster` i `add-band-map` przed archiwizacją tej zmiany (delty `dx-cluster` i `band-map` dopisują wymagania do ich specyfikacji).
