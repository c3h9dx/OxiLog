# Design

## Context

- Aplikacja ma warstwę okien z add-workspace: nowe okno to nowa wartość `WindowKind` i funkcja rysująca zawartość. Okno działa wtedy w obu trybach, z menu Okno i zapamiętanym układem, bez dodatkowego kodu.
- Pozycja własnej stacji jest już w Profilu QSO: pola `my_grid`, `my_lat`, `my_lon` (`station_fields`). Aplikacja zna aktywny profil (`OpenLog::active_profile`).
- Lokator korespondenta jest w polu New QSO (`Entry.grid`) i jest czyszczony po zapisie QSO. Sprawdzanie lokatora (`is_maidenhead`) jest w rdzeniu.
- Program nie ma klienta HTTP ani bibliotek map i ma pozostać mały. W spoczynku nie może zużywać procesora (wymaganie z add-workspace, zadanie 9.2).
- Specyfikacja: `specs/map-view/spec.md`.

## Goals / Non-Goals

**Goals:**
- Rysowanie mapy bez zależności od bibliotek map i bez sieci; dane w pliku programu.
- Obliczenia geograficzne w rdzeniu, bez UI, z testami jednostkowymi na znanych wartościach.
- Brak pracy procesora, gdy nic się nie zmienia: przerysowanie tylko po zmianie danych albo raz na minutę dla terminatora.

**Non-Goals:**
- Przybliżanie, przesuwanie, kliknięcie w mapę, podpowiedzi po najechaniu.
- Strefa szarej linii (zmierzch) jako osobny pas; tylko granica dzień/noc.
- Długa droga (long path) azymutu.

## Decisions

### D1. Dane mapy: Natural Earth 1:110 mln, przekształcone do formatu binarnego w repozytorium

Źródło: zestaw „Admin 0 – Countries” w skali 1:110 mln (domena publiczna). Wielokąty państw dają jednocześnie zarys kontynentów (zewnętrzne krawędzie) i granice (krawędzie wspólne).

Osobny crate narzędziowy `crates/mapdata` (binarka `hlog-mapdata`) czyta plik GeoJSON i zapisuje `crates/app/assets/world-110m.bin`, który jest w repozytorium i trafia do programu przez `include_bytes!`. Zwykła kompilacja nie potrzebuje pliku źródłowego ani sieci. Plik GeoJSON pobiera się ręcznie tylko przy odświeżaniu danych; adres i wersja są zapisane w README narzędzia.

Format pliku (little-endian): nagłówek z wersją formatu, potem lista pierścieni (obrysów) i lista trójkątów wypełnienia lądu. Współrzędne jako `i16` w setnych częściach stopnia (dokładność około 1 km, wystarczająca w skali 1:110 mln). Rozmiar dla danych 1:110 mln: około 100 KB (10 365 punktów, 9 712 trójkątów; indeksy trójkątów to około 60% pliku).

- Alternatywa: GeoJSON wbudowany wprost i parsowany przy starcie. Odrzucona: kilkaset KB w pliku programu, zależność `serde_json` w aplikacji i praca przy każdym starcie.
- Alternatywa: osobny „land” i „boundary lines”. Odrzucona: dwa zestawy danych do utrzymania; same państwa wystarczą do obu warstw.

### D2. Wypełnienie lądu triangulowane w narzędziu, nie w programie

egui wypełnia tylko wielokąty wypukłe; obrysy państw są wklęsłe. Narzędzie dzieli wielokąty na trójkąty (biblioteka `earcutr` tylko w `crates/mapdata`) i zapisuje je w pliku. Program buduje z nich jedną siatkę (`egui::Mesh`) dla lądu oraz linie obrysów.

- Alternatywa: triangulacja przy starcie programu. Odrzucona: nowa zależność w aplikacji bez korzyści, bo dane się nie zmieniają.

### D3. Obliczenia geograficzne w rdzeniu: moduł `geo`

Funkcje bez stanu, z testami:
- środek lokatora Maidenhead (2, 4, 6 i 8 znaków), na bazie istniejącego `is_maidenhead`;
- pozycja stacji z wartości profilu: współrzędne mają pierwszeństwo, potem środek lokatora;
- azymut początkowy i odległość po kole wielkim (wzór haversine, promień Ziemi 6371 km);
- punkt podsłoneczny z czasu UTC (uproszczony algorytm NOAA: deklinacja i równanie czasu, dokładność rzędu 0,1°) i szerokość terminatora dla danej długości: `tan φ = −cos(λ − λ☉) / tan δ`, z osobną obsługą deklinacji bliskiej zera (równonoc).

Rdzeń dostaje czas jako parametr, więc testy są deterministyczne (np. równonoc 12:00 UTC: punkt podsłoneczny blisko 0°, 0°).

- Alternatywa: biblioteka astronomiczna. Odrzucona: potrzebny jest jeden wzór, a dokładność uproszczonego algorytmu wystarcza do schematycznej mapy.

### D4. Okno Mapa czyta stan aplikacji, bez nowych zapytań do rdzenia

Pozycja własna pochodzi z aktywnego profilu, a pozycja korespondenta z `Entry.grid`; obie są już w pamięci aplikacji. Mapa liczy je przy rysowaniu, więc nadąża za wpisywaniem bez żadnej obsługi zdarzeń.

### D5. Rysowanie i bezczynność procesora

- Mapa skaluje się do największego prostokąta 2:1 mieszczącego się w oknie. Siatka lądu i linie obrysów są budowane raz dla danego rozmiaru i trzymane w pamięci podręcznej (klucz: rozmiar w pikselach); przy zwykłym przerysowaniu są tylko kopiowane do warstwy rysowania.
- Terminator: pas pionowych pasków (np. co 2° długości) od linii terminatora do bieguna po stronie nocnej, półprzezroczysty.
- Gdy okno Mapa jest otwarte, program prosi o przerysowanie za 60 s (`request_repaint_after`). Gdy okno jest zamknięte, nie ma żadnych dodatkowych przerysowań.
- Kolory z bieżącego motywu egui (ląd, granice, woda, noc), tak żeby mapa działała w jasnym i ciemnym motywie.

### D6. Dostępność

Rysunek mapy ma jedną nazwę dla czytnika ekranu („Mapa świata”). Wszystkie informacje z mapy (pozycja własna, korespondent, azymut, odległość, brak pozycji) są też pokazane jako zwykłe etykiety tekstowe pod mapą, więc VoiceOver je czyta. W trybie wielookienkowym obowiązuje ograniczenie D9 z add-workspace.

## Risks / Trade-offs

- [Natural Earth przyjmuje jedną wersję spornych granic (np. Krym, Kaszmir)] → Mapa jest schematyczna i nie służy do określania podmiotów DXCC; źródło danych podane w informacjach o programie i README narzędzia.
- [Wielokąty przecinające południk 180° (Rosja, Fidżi) mogłyby rysować poziome kreski przez całą mapę] → Zestaw 1:110 mln dzieli je na tym południku; narzędzie sprawdza, że żaden odcinek obrysu nie jest dłuższy niż 180° długości, i przerywa z błędem.
- [Numeryczna niestabilność terminatora w równonoc (`tan δ ≈ 0`)] → Gdy |δ| jest bardzo małe, terminator jest liczony jako pionowe linie ±90° od punktu podsłonecznego; test jednostkowy dla równonocy.
- [Plik danych w repozytorium jest binarny i trudny do przeglądu] → Narzędzie jest deterministyczne; test w `crates/app` sprawdza nagłówek, liczbę pierścieni i trójkątów oraz zakres współrzędnych.
- [Zmiana rozmiaru okna przebudowuje siatkę lądu] → Budowa jednorazowa na rozmiar, kilka tysięcy wierzchołków; pomiar w zadaniu weryfikacyjnym.

## Open Questions

- Czy przy pustym polu lokatora w New QSO pokazywać korespondenta z lokatora z ostatniego QSO z tym znakiem? Wymagałoby to tylko odczytu z listy wierszy (Last QSO); można dodać później bez zmiany podejścia.
