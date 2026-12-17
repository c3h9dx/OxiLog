# Design: środowisko pracy

## Context

Stan po zmianie `add-log-core` (szczegóły w jej `design.md`):

- Aplikacja (`crates/app`) ma jedno okno systemowe z panelami egui ułożonymi na stałe: wpis, Profile QSO, tabela, podgląd. Widoki wywołują rdzeń przez usługę z kolejką żądań (`Service`), a odpowiedzi przychodzą asynchronicznie.
- Teksty są po polsku w kodzie aplikacji, a także w rdzeniu: komunikaty błędów (`Error`) i etykiety pól stacji (`STATION_FIELDS.label`).
- Lista QSO w aplikacji trzyma pełne rekordy `Qso`, każdy z mapą wszystkich 20 pól stacji. Przy 100 000 QSO program zajmuje około 345 MB.
- Ustawienia kopii programu (multi-op, ostatni log) i położenie okna zapisuje eframe w swoim magazynie danych.
- egui 0.38 potrafi otwierać dodatkowe okna systemowe (viewporty), a na macOS jedno natywne menu (`muda`) obsługuje cały program.

## Goals / Non-Goals

**Goals:**

- Okna programu niezależne od sposobu wyświetlania, tak żeby kolejne zmiany (Mapa, Cluster, Band Map, DXCC) dodawały tylko nowe okno, bez obsługi trybów.
- Brak zużycia procesora w bezczynności przy wielu otwartych oknach (tak jak w `add-log-core`, D1).
- Lista 100 000 QSO z sortowaniem i filtrami bez utraty płynności, przy mniejszym zużyciu pamięci niż dziś.
- Tłumaczenia, które poprawnie odmieniają liczebniki polskie.

**Non-Goals:**

- Układ Contest okna New QSO (zmiana o zawodach).
- Dokowanie podokien i zapisywanie nazwanych układów okien (Profile ustawień).
- Wyszukiwanie znaku z wariantami (DL1ABC/P, SP/DL1ABC) w Last QSO; w tej zmianie dopasowanie jest dokładne.
- Weryfikacja na Windows i Linuksie (zmiana platformowa).

## Decisions

### D1. Okno = panel niezależny od miejsca wyświetlania

Każde okno programu implementuje wspólny interfejs: identyfikator, klucz tytułu, rysowanie zawartości w podanym `Ui`. O tym, gdzie okno jest rysowane, decyduje warstwa okien:

```
 Okno (New QSO, Log, Last QSO, Edycja QSO, ...)    fn ui(&mut self, ui, ctx_aplikacji)
        |
        +-- tryb jednookienkowy:  egui::Window wewnątrz okna głównego
        +-- tryb wielookienkowy:  viewport (okno systemowe)
 Ustawienia: tak samo jak pozostałe okna (zmiana po spike'u 1.1, patrz D9)
```

Stan okien (wpisany znak, filtry Logu) należy do aplikacji, a nie do opakowania, więc przełączenie trybu tylko zmienia opakowanie i niczego nie gubi.

Alternatywy:

- **Globalny przełącznik egui `set_embed_viewports`**: osadza wszystkie viewporty naraz i nie daje kontroli nad pojedynczym oknem. Odrzucone.
- **egui_dock**: dokowanie, którego nie chcemy (wybrano podokna MDI). Odrzucone.

### D2. Viewporty natychmiastowe (`show_viewport_immediate`)

Okna systemowe rysujemy wywołaniem natychmiastowym, z dostępem do `&mut` stanu aplikacji w tej samej klatce. Viewporty odroczone (`show_viewport_deferred`) wymagałyby stanu współdzielonego przez `Arc<Mutex<…>>` i synchronizacji między oknami. Koszt: przerysowanie jednego okna przerysowuje wszystkie. Przy rysowaniu tylko na żądanie (bez ciągłej animacji) bezczynność nadal nie zużywa procesora, co sprawdza spike (zadanie 1.1).

### D3. Okno główne zmienia rolę

```
 tryb                okno główne (viewport ROOT) zawiera
 jednookienkowy      menu (Win/Linux) + obszar podokien + pasek stanu
 wielookienkowy      menu (Win/Linux) + New QSO + pasek stanu
```

- **Zamknięcie okna głównego** kończy program. Zamknięcie innego okna systemowego tylko je ukrywa; wraca z menu okien.
- **Położenie i rozmiar okna głównego** zapisujemy osobno dla każdego trybu, bo okno główne ma w nich różne rozmiary (cały pulpit roboczy kontra małe New QSO). Przy przełączeniu program wysyła oknu polecenia zmiany rozmiaru i położenia (`ViewportCommand`).
- **Położenia** podokien MDI zapisujemy względem okna głównego, a okien systemowych w układzie ekranu. Przy odtwarzaniu program przesuwa okno, które wypadłoby poza widoczny obszar, na przykład po odłączeniu monitora.

### D4. Ustawienia lokalne

Jedna struktura ustawień z numerem wersji, zapisywana w magazynie eframe:

- tryb okien;
- język;
- nazwa stanowiska;
- multi-op;
- ostatni log;
- układ okien dla każdego trybu: otwarte okna, ich prostokąty i prostokąt okna głównego.

Pola mają wartości domyślne (`serde(default)`), więc ustawienia z `add-log-core` (multi-op, ostatni log) wczytują się bez utraty danych. Nazwa stanowiska jest tylko ustawieniem lokalnym; w QSO jej nie zapisujemy (to zadanie przyszłej zmiany o zawodach, jeśli okaże się potrzebne).

### D5. Tłumaczenia: Fluent

Biblioteka `fluent-bundle`, pliki `.ftl` dla `pl` i `en` wbudowane w program (`include_str!`). Klucze są po angielsku, na przykład `window-log-title` i `field-my_grid`. W kodzie wywołujemy pomocnika `tr("klucz", argumenty)`. Język przy pierwszym uruchomieniu bierzemy z systemu (`sys-locale`).

- **Liczebniki:** Fluent wybiera formę według reguł CLDR (`one`, `few`, `many`, `other`), co załatwia polskie „1 łączność, 2 łączności, 5 łączności”.
- **Brak tekstu:** gdy w wybranym języku brakuje klucza, program używa wersji angielskiej. Test sprawdza, że w obu plikach są te same klucze.
- **Rdzeń bez tekstów:** `Error` niesie rodzaj błędu i identyfikator pola (kolumnę), a tekst dla użytkownika składa aplikacja. `Display` błędu zostaje po angielsku, do logów diagnostycznych. Etykiety pól stacji przechodzą z `STATION_FIELDS` do tłumaczeń (`field-<kolumna>`).
- **Menu macOS (`muda`)** ma teksty ustawiane przy tworzeniu. Po zmianie języka program zmienia teksty pozycji menu (`set_text`).

Alternatywy:

- **`rust-i18n`**: prostsze pliki YAML, ale bez reguł liczebników. Odrzucone.
- **gettext**: wymaga katalogów `.mo` i narzędzi poza Rustem. Odrzucone.

### D6. Lista QSO: lekkie wiersze w pamięci aplikacji

Rdzeń zwraca dla listy lekkie wiersze. Wiersz ma tylko kolumny okna Log, z wartościami efektywnymi, oraz maskę bitową nadpisanych kolumn. Pełny rekord `Qso` jest pobierany dopiero dla okna Edycja QSO.

Sortowanie, wyszukiwanie i filtrowanie działają na wektorze wierszy w aplikacji. Okno Log i Last QSO trzymają tylko wektory indeksów do wspólnej listy:

```
  wspólna lista wierszy (Vec<QsoRow>)  <- jedno zapytanie przy otwarciu logu,
        |                                 dopisywanie po zapisie QSO,
        |                                 przeładowanie po zmianie profilu
        +-- Log:      indeksy po filtrze + sortowaniu
        +-- Last QSO: indeksy wierszy z dokładnie tym znakiem
```

Szacunek dla 100 000 QSO to około 25 MB zamiast około 300 MB, a sortowanie trwa kilkadziesiąt milisekund. Alternatywą jest sortowanie i stronicowanie w SQL (`ORDER BY` z `LIMIT`): mniej pamięci, ale zapytanie przy każdym przewinięciu i każdej zmianie filtra, oraz trudniejsze utrzymanie spójności z nowymi QSO. Wrócimy do niej przy logach rzędu miliona QSO.

### D7. Schemat w wersji 2: lokator korespondenta

Migracja 2:

- dodaje do `qso` kolumnę `grid TEXT` (ADIF `GRIDSQUARE`);
- odtwarza widok `qso_effective`, żeby zawierał nową kolumnę.

Rdzeń sprawdza format Maidenhead: pary znaków `A–R`, `0–9`, `A–X`, `0–9`, czyli 2, 4, 6 albo 8 znaków. Wielkie litery wymusza normalizacja, jak dla innych pól.

Edycja zapisanego QSO to nowa operacja rdzenia. Korzysta z tej samej walidacji co zapis i nie zmienia operatora ani `profile_id`.

Starsza wersja programu otwierająca log w wersji 2 dostaje błąd „schemat nowszy” (mechanizm z `add-log-core`, D8).

### D8. Menu

- **macOS:** menu „Okno” z pozycjami okien i przełącznikiem trybu, a „Ustawienia…” w menu programu ze skrótem ⌘, (zwyczaj macOS).
- **Windows i Linux:** te same polecenia w pasku menu egui okna głównego.

Obie wersje korzystają z jednej listy poleceń, żeby nie rozjechały się przy dodawaniu kolejnych okien.

### D9. Dostępność

Każde okno systemowe ma własne drzewo dostępności (AccessKit na viewport). Podokna MDI i okna systemowe dostają rolę grupy i nazwę z tytułu okna, tak samo jak panele w `add-log-core` (VoiceOver czytał rolę `Pane` jako „unknown”). Spike (zadanie 1.1) pokazał, że w eframe 0.38.1 drzewo dostępności ma tylko okno główne; dodatkowe okna systemowe są dla czytnika ekranu puste (szczegóły w Risks). Decyzja użytkownika:

- Tryb jednookienkowy jest trybem w pełni dostępnym i domyślnym. Wszystkie okna, także Ustawienia, są w nim podoknami okna głównego, więc VoiceOver widzi wszystko, łącznie z zarządzaniem Profilami QSO (dostępnym już w `add-log-core`).
- Tryb wielookienkowy ma znane ograniczenie: VoiceOver widzi tylko okno główne (New QSO). Opis ograniczenia pojawia się przy przełączniku trybu w Ustawieniach.
- Pierwotny pomysł „Ustawienia zawsze osobnym oknem” odrzucono, bo odebrałby dostępność zarządzaniu Profilami QSO w obu trybach.

## Risks / Trade-offs

- **[Natywne menu macOS i kilka okien systemowych]** Menu `muda` jest jedno dla programu, ale polecenia muszą trafić do właściwego okna, a okna egui mogą przejmować skróty. → Spike (1.1) sprawdza ⌘O, ⌘, i menu „Okno” przy fokusie w różnych oknach.
  **Wynik spike'a 1.1 (eframe 0.38.1, macOS):** polecenia menu `muda` (Operator, Ustawienia, Okno) docierają do programu przy fokusie zarówno w oknie głównym, jak i w dodatkowym; program odczytuje, które okno ma fokus (`ViewportInfo::focused`), więc może skierować polecenie do właściwego okna. Polecenia wywoływano z paska menu; same skróty klawiszowe (⌘O, ⌘,) obsługuje menu systemowe niezależnie od okna, ale przy fokusie w dodatkowym oknie trzeba je jeszcze nacisnąć ręcznie przy przeglądzie (zadanie 9.1). Bezczynność przy trzech oknach: 0 ms CPU w 30 s (`ps`), pamięć ok. 84 MB.
- **[Drzewo dostępności w dodatkowych viewportach]** Nie sprawdzaliśmy go w `add-log-core`. → Spike (1.1). Jeśli VoiceOver nie widzi pól w dodatkowym oknie, tryb wielookienkowy dostaje ograniczenie opisane w ryzykach, a domyślnym trybem zostaje jednookienkowy.
  **Wynik spike'a 1.1: drzewo dostępności nie działa w dodatkowych oknach.** Okno główne pokazuje pola z nazwami (np. pole tekstowe „Znak” w grupie „Okno główne”), a dodatkowe okna (Log, Mapa) mają w drzewie tylko puste grupy, bez pól i przycisków, mimo że są widoczne na ekranie. Przyczyna w eframe 0.38.1: `init_accesskit` wywoływane jest tylko dla okna głównego (`wgpu_integration.rs`, tworzenie okna głównego), a `Viewport::initialize_window` dla dodatkowych viewportów tworzy `egui_winit::State` bez adaptera AccessKit. Nie da się tego obejść z kodu aplikacji; to najnowsza wersja eframe. → Decyzja użytkownika: przyjąć ograniczenie trybu wielookienkowego, bez łatania eframe (D9). Gdy egui doda AccessKit dla dodatkowych viewportów, ograniczenie znika bez zmian w HLog; warto to sprawdzać przy aktualizacji eframe.
- **[Migotanie przy przełączaniu trybu]** Zmiana rozmiaru okna głównego i otwieranie okien systemowych dzieją się w jednej klatce. → Akceptowalne przy rzadkim przełączaniu; sprawdzane ręcznie.
- **[Duża zmiana tekstów]** Przeniesienie wszystkich tekstów do tłumaczeń dotyka całego interfejsu. → Robimy to na początku (grupa 2), zanim powstaną nowe okna, i pilnujemy testem zgodności kluczy obu języków.
- **[Pamięć listy QSO]** Wiersze w pamięci rosną liniowo z rozmiarem logu. → Przy 100 000 QSO około 25 MB; przy znacznie większych logach przejście na stronicowanie w SQL (D6).

## Migration Plan

- **Log:** migracja schematu 1 → 2 wykonuje się automatycznie przy otwarciu logu (mechanizm z `add-log-core`). Powrotu nie ma: log w wersji 2 otwiera tylko nowa wersja programu.
- **Ustawienia:** stare ustawienia wczytują się z wartościami domyślnymi nowych pól. Tryb okien przy pierwszym uruchomieniu nowej wersji to jednookienkowy.
