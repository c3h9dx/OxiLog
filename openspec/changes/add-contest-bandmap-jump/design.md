# Design

## Context

Motywacja: proposal.md, „Why”. Stan, który wyznacza rozwiązanie:

- `App::open_spot` (`crates/app/src/app.rs`) robi już wszystko, co kliknięcie stacji: `apply_spot`, czyszczenie odebranej grupy, `tune` i fokus w New QSO w obu trybach okien.
- `tune` od razu zmienia częstotliwość w New QSO, a radio dostaje polecenie. `rig_state`, z którego Band Mapa bierze moją częstotliwość, zmienia się dopiero po następnym odczycie (domyślnie co 500 ms).
- Radio może zaokrąglić częstotliwość, np. do 10 Hz, a `follow_rig` wpisuje odczyt do New QSO. Spoty z WSJT-X mają dokładność 1 Hz.
- `add-bandmap-mode-filter` dodaje do `visible_spots` dopasowanie spotu do filtra; `shown_spots` zostaje bez filtra.
- Reguła duplikatu to `is_dupe` w stanie zawodów. `SpotMark.call_new` ma inne znaczenie: jest fałszywe także dla spotu bez emisji i dla stacji spoza zasad zawodów.
- Ctrl/Cmd+↑/↓ w `on_event` ma dziś tylko okno Operator. Pole tekstowe iced nie używa strzałek w górę i w dół.
- Przyciski Run i S&P wysyłają `SetRunMode`, a skrót Ctrl+R `ToggleRun`; oba zmieniają tylko `contest_mode`.
- Pole tekstowe iced 0.14 wstawia każdy znak, który niesie naciśnięcie klawisza, także z Altem. Na macOS Option+Q daje znak specjalny, a Option+U w części układów klawiatury jest martwym klawiszem, który przejmuje edytor metody wprowadzania, zanim iced zobaczy naciśnięcie. `on_event` dostaje zdarzenie obok pola tekstowego, a nie przed nim.
- Esc przerywa CW przez `RigCommand::StopMorse` i czyści `cw_until`.

## Goals / Non-Goals

**Goals:**

- Wybór następnej stacji jako czysta funkcja, testowana bez interfejsu i radia.
- Jedna ścieżka wypełniania New QSO dla kliknięcia i skoku.
- Alt+Q i Alt+U nigdy nie zmieniają tekstu w polach New QSO.

**Non-Goals:**

- Pamięć częstotliwości S&P: użytkownik potrzebuje powrotu na Run, a następną stację daje skok.
- Ogólny mechanizm skrótów klawiszowych albo ich konfiguracja.

## Decisions

### D1. Lista stacji do skoku

Kandydaci to `shown_spots` z bieżącego pasma po dopasowaniu do filtra emisji, bez ograniczenia do widocznego zakresu, z odrzuconymi duplikatami. Bieżące pasmo to pasmo Band Mapy, czyli mojej częstotliwości. Dopasowanie filtra jest tą samą funkcją, z której korzysta `visible_spots`.

Duplikaty sprawdza `is_dupe`, a nie `call_new`. Spot bez emisji ma pasować do każdego filtra, a `call_new` pominąłby go w zawodach liczonych na pasmo i emisję. Dla takiego spotu duplikat ocenia dopiero New QSO, po bieżącej emisji.

Bez wczytanego stanu zawodów skrót nic nie robi, bo nie da się rozpoznać duplikatów.

### D2. Punkt wyjścia

Stacje są uporządkowane według pary (częstotliwość, znak). Skok bierze pierwszą większą albo ostatnią mniejszą od punktu wyjścia:

- wybrany spot (`spot_selected`), jeśli leży najwyżej 100 Hz od częstotliwości w New QSO,
- w przeciwnym razie sama częstotliwość z New QSO, bez stacji leżących dokładnie na niej.

Częstotliwość z New QSO, a nie z `rig_state`, bo zmienia się od razu przy skoku; inaczej drugie szybkie naciśnięcie wybrałoby tę samą stację. Punkt oparty na spocie rozróżnia stacje na jednej częstotliwości i nie zacina się, gdy radio zaokrągli częstotliwość w dół. Po ręcznym przestrojeniu dalej niż 100 Hz liczy się nowa częstotliwość.

Rozważone: zapamiętany numer pozycji na liście. Nowe i wygasające spoty przesuwałyby go.

### D3. Skok

Osobna metoda `jump_spot(up)` w `App`: znajduje stację, a gdy jej nie ma, kończy bez zmian. W przeciwnym razie przerywa nadawany komunikat CW (ta sama operacja co przy Esc, wydzielona do wspólnej metody), przechodzi na S&P według D5 i woła `open_spot`. Polecenia idą do radia jednym kanałem, więc zatrzymanie nadawania wyprzedza przestrojenie.

`open_spot` się nie zmienia: kliknięcie spotu nadal nie przełącza trybu Run i nie przerywa CW.

### D4. Miejsce skrótu w `on_event`

Gałąź stoi za obsługą okna Operator i Cabrillo. Działa, gdy tryb pracy to Contest z aktywnymi zawodami, Band Mapa pokazuje skalę, żadne okno dialogowe nie jest otwarte i zdarzenie pochodzi:

- z okna z formularzem New QSO przy aktywnym New QSO (`entry_active`), tak jak klawisze F,
- albo z osobnego okna Band Map.

`captured` nie ma znaczenia, bo fokus jest zwykle w polu znaku. `modifiers.command()` daje Cmd na macOS i Ctrl w pozostałych systemach.

Wymaganie otwartej Band Mapy sprawia, że operator zawsze widzi filtr i stacje, po których skacze.

### D5. Pamięć częstotliwości Run

`App` dostaje `run_place: Option<(i64, String)>` z częstotliwością i emisją z New QSO. Jedna metoda `set_contest_mode(mode)` zastępuje bezpośrednie przypisania `contest_mode` w `SetRunMode`, `ToggleRun` i skoku: przy przejściu z Run na S&P zapisuje bieżące miejsce. Kolejne skoki w S&P go nie zmieniają. `ToggleRun` wysyła odtąd Alt+U, a gałąź Ctrl+R w `on_event` jest usuwana. Pusta albo błędna częstotliwość zostawia poprzednie miejsce.

Źródłem jest New QSO, a nie `rig_state`, z tego samego powodu co w D2. Miejsce jest kasowane przy zmianie zawodów, zamknięciu lub zmianie logu i wyjściu z Contest. Nie trafia do ustawień: po ponownym uruchomieniu częstotliwość jest zwykle już zajęta.

### D6. Alt+Q

`return_to_run()`: w trybie Run nic nie robi, bo zapamiętane miejsce może być starsze niż to, na którym operator teraz woła. W S&P przerywa nadawany CW, ustawia Run i, jeśli jest zapamiętane miejsce, czyści łączność tak jak Esc i woła `tune` z zapamiętaną częstotliwością i emisją. Fokus wraca do pola znaku. Bez zapamiętanego miejsca zmienia tylko tryb.

Czyszczenie jest potrzebne, bo wpisana stacja była na innej częstotliwości: zostawiona trafiłaby do logu z częstotliwością Run.

### D7. Przechwytywanie Alt+Q i Alt+U

Skróty muszą zostać zabrane, zanim dotrą do pola tekstowego. Warunek działania jest ten sam co dla skoku (D4), ale bez wymagania otwartej Band Mapy.

- **Windows i Linux:** mały widżet owijający zawartość okna dostaje zdarzenie przed polami. Przy Alt bez Ctrl i literze Q albo U przechwytuje je i wysyła komunikat. Ctrl+Alt jest wyłączony, bo tak Windows zgłasza AltGr, używany do polskich liter.
- **macOS:** lokalny monitor zdarzeń AppKit (`NSEvent`), instalowany razem z menu systemowym. Zabiera naciśnięcie przed metodą wprowadzania, więc działa też tam, gdzie Option+U jest martwym klawiszem. Litera jest rozpoznawana bez modyfikatorów. Monitor czyta znacznik, czy skróty są teraz aktywne, więc poza Contest Option działa jak zwykle.

Rozważone: usuwanie wstawionego znaku po fakcie (zależy od kolejności komunikatów i nie działa dla martwych klawiszy) oraz traktowanie Option jako Alt w całym oknie (iced tego nie udostępnia, a polskie litery przestałyby działać w innych polach).

### D8. Bez wpisów w Dzienniku

Zmiana trybu i powrót na Run to zwykła praca w formularzu, bez wpisów także dziś. Skok robi to samo co kliknięcie spotu, które też nie ma wpisów. Błędy radia zapisuje istniejąca obsługa radia.

## Risks / Trade-offs

- [Skok kasuje niezapisany wpis w New QSO, także odebraną wymianę] → Tak samo działa kliknięcie spotu; opisane w README.
- [Odczyt z radia wysłany między dwoma szybkimi skokami może na chwilę cofnąć częstotliwość w New QSO] → Następny odczyt ją poprawia; jest to istniejące zachowanie śledzenia radia. Kolejny skok w tej chwili liczy się od częstotliwości z odczytu.
- [Skok może trafić na stację spoza zawodów, np. FT8 podczas zawodów CW] → Do tego służy filtr emisji.
- [Przypadkowy skok w Run zmienia częstotliwość, na której operator wołał CQ] → Alt+Q wraca na nią.
- [Kliknięcie spotu w trybie Run nie przełącza na S&P, więc nie zapamiętuje miejsca, a późniejsze wyjście z Run zapamięta częstotliwość spotu] → Istniejące działanie kliknięcia zostaje; operator może najpierw nacisnąć Alt+U.
- [Alt+Q kasuje niezapisany wpis z S&P] → Zamierzone (D6); opisane w README.
- [Zachowanie klawiszy zależy od systemu i układu klawiatury] → Ręczne sprawdzenie na macOS z układem polskim i US.
