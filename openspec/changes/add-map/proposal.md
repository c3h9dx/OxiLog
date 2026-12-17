# Proposal

## Why

Operator chce widzieć na mapie, gdzie jest on sam i gdzie jest stacja, z którą właśnie pracuje, oraz gdzie na świecie jest dzień, a gdzie noc. Od tego zależy, w którą stronę i na jakim paśmie szukać łączności. Szkielet okien (add-workspace) i lokator korespondenta w New QSO są już gotowe, więc Mapa może teraz powstać jako zwykłe okno, bez zmian w obsłudze trybów.

## What Changes

- Nowe okno **Mapa**, otwierane z menu Okno, działające w trybie jednookienkowym i wielookienkowym jak pozostałe okna.
- Mapa **wyłącznie w projekcji prostokątnej** (equirectangular), **schematyczna**: zarys kontynentów i granice państw. Bez kafelków, rzeźby terenu, nazw miejscowości i innych warstw.
- Dane konturów **wbudowane w program** (Natural Earth, kraje w skali 1:110 mln, domena publiczna): mapa działa bez internetu, np. na szczycie SOTA.
- **Moja pozycja** z aktywnego Profilu QSO: szerokość i długość geograficzna, a gdy ich brak, środek lokatora stacji.
- **Pozycja korespondenta** ze środka lokatora wpisanego w New QSO, linia między stacjami oraz azymut i odległość.
- **Terminator słoneczny**: zacieniona strona nocna, liczona lokalnie z godziny UTC i odświeżana co minutę.
- Poza zakresem: indeks K i SFI (pierwsze pobieranie danych z internetu, osobna zmiana w przyszłości), zastępcza pozycja korespondenta ze środka kraju DXCC (przyjdzie z danymi DXCC), inne projekcje, przybliżanie i przesuwanie mapy.

## Capabilities

### New Capabilities

- `map-view`: okno Mapa: projekcja i zawartość mapy schematycznej, pozycja własna i korespondenta, azymut i odległość, terminator słoneczny, praca bez internetu.

### Modified Capabilities

Brak. Wymaganie „Okna programu” (workspace-windows) powstaje dopiero w zmianie add-workspace, która nie jest jeszcze zarchiwizowana; dostępność okna Mapa z menu opisuje wymaganie w `map-view`.

## Impact

- **Kod aplikacji** (`crates/app`): nowe okno `WindowKind::Map` i jego widok (rysowanie wielokątów w egui), pozycja w menu Okno, tłumaczenia pl i en.
- **Rdzeń** (`crates/core`): obliczenia geograficzne bez UI: środek lokatora Maidenhead, azymut i odległość po kole wielkim, położenie Słońca i terminator. Testy jednostkowe.
- **Dane**: kontury Natural Earth przekształcone przy budowie do zwartego formatu binarnego, wbudowanego w plik programu (około 100 KB). Narzędzie przekształcające w repozytorium; plik źródłowy Natural Earth nie jest potrzebny do zwykłej kompilacji.
- **Zależności**: bez nowych bibliotek map; ewentualnie mała biblioteka do odczytu GeoJSON tylko w narzędziu przekształcającym.
- **Zależność od zmian**: wymaga add-workspace (okna, lokator korespondenta w New QSO).
