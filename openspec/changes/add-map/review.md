# Opis przeglądu: add-map

## Grupa 1: obliczenia geograficzne w rdzeniu

- Moduł `crates/core/src/geo.rs`, 6 testów jednostkowych: środek lokatora (2–8 znaków), pozycja stacji
  z profilu, azymut i odległość (JO90 → JO62: 300°, 471 km), Słońce w równonoc i przesilenie, terminator
  bez wartości nieskończonych, zgodność przedziału nocy z wysokością Słońca na siatce punktów.
- Poprawione wartości oczekiwane w tekście zadań: KN09 → 21° E 49,5° N; w równonoc o 12:00 UTC Słońce
  nad 1,9° E (równanie czasu).

## Grupa 2: dane mapy

- Narzędzie `crates/mapdata` (`hlog-mapdata`), 6 testów: kwadrat, wielokąt wklęsły, dziura, odrzucenie
  odcinka przez 180°, dopuszczenie odcinka wzdłuż bieguna, pominięcie trójkątów o zerowym polu, zapis.
- Dane: Natural Earth `ne_110m_admin_0_countries.geojson` (838 KB, 177 państw, wersja 5.2.0-pre,
  pobrane 2026-12-17 za zgodą użytkownika do katalogu tymczasowego; plik źródłowy nie jest w repozytorium).
- Wynik `crates/app/assets/world-110m.bin`: 289 obrysów, 10 365 punktów, 9 712 trójkątów, **100 904 B**
  (projekt zakładał kilkadziesiąt KB; poprawione na około 100 KB). Dwa przebiegi narzędzia dają
  identyczny plik.
- Ustalenia z danych: obrys Antarktydy zawiera odcinek wzdłuż bieguna 180° → −180° (dolna krawędź mapy),
  dopuszczony; earcut dawał trójkąty o zerowym polu po zaokrągleniu do 0,01°, pomijane (72 trójkąty).
- Odczyt w aplikacji `crates/app/src/worldmap.rs`, 2 testy: dane wbudowane (nagłówek, zakresy, Kraków
  na lądzie, środek Atlantyku nie) i odrzucenie błędnych danych.
