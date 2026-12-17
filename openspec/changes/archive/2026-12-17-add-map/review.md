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

## Grupa 3: okno Mapa

- Tryb jednookienkowy (podokno) i wielookienkowy (okno systemowe „Mapa – HLog”): okno z menu Okno,
  ląd i granice, terminator (trapezy co 1°), mapa w całości w proporcji 2:1 przy dwóch różnych rozmiarach
  okna (około 500 px i około 1000 px szerokości mapy).
- Znaczniki: własna stacja KN09AB z profilu „Domyślny”, korespondent JO62 z New QSO, droga po kole
  wielkim, opis „Azymut 310°, odległość 625 km”; profil SOTA bez pozycji → „Pozycja stacji nieznana”;
  po zapisie QSO znacznik korespondenta znika (licznik 20 → 21).
- Dostępność: węzeł AXImage „Mapa świata”, opisy pod mapą jako tekst; kropki znaczników rysowane,
  więc czytnik nie czyta „●”.
- Naprawione artefakty: „szpilki” egui na punktach zerowej odległości i ostrych zawróceniach obrysu
  (usuwanie punktów bliższych niż 0,5 px, podział obrysu na łamane w miejscach zawróceń); testy.
- Procesor: bez okna Mapa 0 ms w 10 s; tryb wielookienkowy, wszystkie okna otwarte z Mapą: 60 ms w 65 s.
  Mapa sama prosi o przerysowanie raz na minutę; pozostałe klatki pochodzą ze zdarzeń wejścia
  (egui podaje je jako przyczynę). Pierwszy pomiar w tej rundzie (2,09 s w 65 s) nie powtórzył się.
- Praca bez sieci: okno nie ma kodu sieciowego, dane są wbudowane (`include_bytes!`), aplikacja nie ma
  zależności sieciowych. Użytkownik sprawdził ręcznie: przy wyłączonym Wi-Fi mapa działa.
