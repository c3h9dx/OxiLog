# Tasks

## 1. Obliczenia geograficzne w rdzeniu (D3)

- [x] 1.1 Dodać moduł `geo` w `crates/core`: środek lokatora Maidenhead (2, 4, 6, 8 znaków; niepoprawny → brak), pozycja stacji z wartości profilu (współrzędne przed lokatorem). Weryfikacja: testy jednostkowe: JO90 → 19° E 50,5° N, KN09 → 21° E 49,5° N, JO62QM i długość 8 znaków, lokator niepoprawny i pusty, profil z samymi współrzędnymi, z samym lokatorem, z oboma (wygrywają współrzędne), bez obu.
- [x] 1.2 Azymut początkowy i odległość po kole wielkim. Weryfikacja: testy: JO90 → JO62 około 300° i 471 km (scenariusz z `map-view`), punkty antypodalne i ten sam punkt (0 km), azymut na północ i na wschód na równiku.
- [x] 1.3 Punkt podsłoneczny z czasu UTC i szerokość terminatora dla długości geograficznej, z obsługą równonocy. Weryfikacja: testy: równonoc 2024-03-20 12:00 UTC → punkt podsłoneczny 0° ± 0,5° N, 1,9° ± 0,5° E (przesunięcie o równanie czasu); przesilenie czerwcowe → deklinacja 23,4° ± 0,2°; w równonoc o 12:00 UTC południk 0° po stronie dziennej, 180° po nocnej; brak wartości nieskończonych przy deklinacji bliskiej zera.

## 2. Dane mapy (D1, D2)

- [x] 2.1 Dodać crate narzędziowy `crates/mapdata` (binarka `hlog-mapdata`, zależności `serde_json` i `earcutr` tylko tutaj): czyta GeoJSON Natural Earth „Admin 0 – Countries” 1:110 mln, zapisuje pierścienie obrysów i trójkąty lądu w formacie binarnym z D1, przerywa z błędem przy odcinku dłuższym niż 180° długości. README z adresem i wersją danych oraz licencją (domena publiczna). Weryfikacja: test jednostkowy narzędzia na małym GeoJSON (kwadrat i wielokąt wklęsły: liczba trójkątów, zakres współrzędnych, odrzucenie odcinka przez 180°).
- [x] 2.2 Pobrać plik Natural Earth (za zgodą użytkownika), wygenerować `crates/app/assets/world-110m.bin` i dodać go do repozytorium; dodać w aplikacji odczyt pliku wbudowanego przez `include_bytes!`. Weryfikacja: test w `crates/app`: poprawny nagłówek, liczba pierścieni i trójkątów większa od zera, wszystkie współrzędne w zakresie ±180°/±90°; rozmiar pliku podany w opisie przeglądu (oczekiwane około 100 KB).

## 3. Okno Mapa (map-view)

- [ ] 3.1 Dodać `WindowKind::Map` z pozycją w menu Okno (także w natywnym menu macOS) i tłumaczeniami pl i en; okno rysuje mapę w największym prostokącie 2:1 mieszczącym się w oknie: ląd z siatki trójkątów, obrysy, kolory z motywu, siatka i obrysy w pamięci podręcznej dla rozmiaru (D5). Weryfikacja: ręcznie na paczce w obu trybach okien: scenariusze „Otwarcie okna Mapa”, „Zmiana rozmiaru okna” i „Praca bez sieci” (Wi-Fi wyłączone); zrzut ekranu w opisie przeglądu; test kluczy tłumaczeń przechodzi.
- [x] 3.2 Znacznik własnej stacji z aktywnego profilu i znacznik korespondenta z lokatora w New QSO, linia między nimi, etykiety tekstowe pod mapą: pozycje, azymut, odległość, informacja o nieznanej pozycji stacji (D4, D6). Weryfikacja: ręcznie scenariusze „Pozycja z lokatora profilu”, „Zmiana aktywnego profilu”, „Profil bez pozycji”, „Wpisanie lokatora”, „Wyczyszczenie pól po zapisie” i „Azymut i odległość” na logu testowym; VoiceOver czyta etykiety pod mapą w trybie jednookienkowym.
- [x] 3.3 Terminator słoneczny: półprzezroczysta strona nocna, przerysowanie co 60 s tylko przy otwartym oknie Mapa (D5). Weryfikacja: ręcznie porównanie położenia terminatora z godziną UTC (zrzut ekranu w opisie przeglądu); bezczynność procesora mierzona `ps`: przy otwartym oknie Mapa najwyżej jedno krótkie przerysowanie na minutę, przy zamkniętym 0 ms CPU w 10 s.

## Workflow follow-up

- Przed archiwizacją tej zmiany zarchiwizować add-workspace (ta zmiana korzysta z jej okien i lokatora korespondenta).
- Weryfikacja okna Mapa na Windows i Linuksie w zmianie add-platforms.
