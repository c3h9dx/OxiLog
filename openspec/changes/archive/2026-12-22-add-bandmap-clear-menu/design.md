# Design

## Context

Motywacja: proposal.md, „Why”. Stan, który wyznacza rozwiązanie:

- Band Mapa nie ma własnych spotów. `band_map_window` (`crates/app/src/bandmap.rs`) czyta wspólną listę `app.spots` (`SpotList`), z której korzystają też okna Cluster i DX-pedition. `visible_spots` wybiera pasmo, potem najnowszy spot na parę znak i emisja, a na końcu widoczny zakres.
- Każdy wpis `SpotList` ma stały, rosnący `id`. Ten sam spot z innego serwera dopisuje tylko źródło do istniejącego wpisu, bez nowego `id`. Lista ma najwyżej 1000 spotów z 60 minut i nie jest zapisywana na dysk.
- Skala to `canvas` z własną obsługą myszy: lewy przycisk wybiera spot albo przestraja radio, kółko zmienia rozpiętość. Prawy przycisk nie jest używany nigdzie w programie.
- Menu rysowane przez program jest już w `menu_dropdown` (`ui.rs`): `stack!` z warstwą łapiącą kliknięcia i `pin` z listą przycisków.
- Zawartość okna jest wspólna dla ramki i okna systemowego (`App::contents`).
- Esc obsługuje `App::on_event`. Przy fokusie w polu New QSO czyści łączność.

## Goals / Non-Goals

**Goals:**

- Jeden mechanizm ukrywania dla obu poleceń, bez zmian w `crates/core`.
- Reguły czyszczenia jako czyste funkcje, testowane bez interfejsu.
- To samo menu w trybie jednookienkowym i wielookienkowym.

**Non-Goals:**

- Ogólny mechanizm menu podręcznych dla innych okien.
- Systemowe menu kontekstowe (`muda`).
- Zapamiętywanie czyszczenia po zamknięciu programu.

## Decisions

### D1. Zbiór ukrytych numerów spotów

`App` dostaje `bandmap_hidden: HashSet<u64>` z `id` wyczyszczonych spotów. Polecenia dopisują do niego numery, a Band Mapa pomija spoty ze zbioru. Nowy spot ma nowe `id`, więc pojawia się sam, a duplikat z drugiego serwera zostaje ukryty razem z pierwowzorem.

Numery spotów, których nie ma już na liście, są usuwane w `refresh_spot_marks`, tam gdzie program robi to samo ze `spot_marks`. Zbiór ma więc najwyżej tyle pozycji co lista.

Rozważone: usuwanie z `SpotList` (znikałyby też z Clustera, wbrew decyzji użytkownika) oraz zapamiętanie czasu czyszczenia (czas spotu ma dokładność do minuty, więc spot z tej samej minuty odebrany po czyszczeniu zostałby błędnie ukryty; do tego osobny próg dla każdego pasma).

### D2. Ukrywanie po wyborze najnowszego spotu

Kolejność: najnowszy spot na trójkę (pasmo, znak, emisja), potem odrzucenie ukrytych, potem pasmo i widoczny zakres. Gdyby ukryte spoty odpadały wcześniej, starszy spot tej samej stacji, np. z odpowiedzi `sh/dx`, wskoczyłby na skalę w miejsce wyczyszczonego.

Pierwsze dwa kroki to osobna funkcja `shown_spots(spots, hidden)` dla wszystkich pasm. Korzystają z niej `visible_spots` i warunki aktywności poleceń. Dodanie pasma do klucza nie zmienia obecnego wyniku, bo dziś wybór i tak odbywa się w obrębie jednego pasma.

### D3. Co ukrywają polecenia

- **Starsze niż 15 min:** wszystkie spoty pasma z `now - time > FADE_AFTER`. To ta sama stała i to samo porównanie, które decydują o bledszym kolorze, więc znika dokładnie to, co operator widzi jako blade.
- **Wszystkie pasma:** wszystkie numery z listy w chwili wyboru.

Komunikat pierwszego polecenia niesie nazwę pasma z chwili narysowania menu, a nie pasmo z chwili obsługi. Przestrojenie radia przy otwartym menu najpierw zmienia napis, więc polecenie zawsze dotyczy pasma, które operator przeczytał.

Polecenie jest aktywne, gdy `shown_spots` ma choć jeden spot, którego ono dotyczy.

### D4. Menu jako warstwa w oknie Band Map

Płótno na prawy przycisk wysyła `Message::BandMapMenu(Some(miejsce))` i przechwytuje zdarzenie. Miejsce liczy czysta funkcja z położenia kursora, rozmiaru menu i rozmiaru płótna: menu przy prawej i dolnej krawędzi przesuwa się do środka, a w oknie węższym niż menu zwęża się do szerokości okna.

`band_map_window` zwraca `stack!` ze skalą, warstwą łapiącą i menu, w stylu `menu_dropdown` (wspólny styl ramki wydzielony do jednej funkcji). Przy zamkniętym menu stos ma pustą warstwę, żeby drzewo widżetów i stan płótna się nie przebudowywały, tak jak robią to `modal` i `menu_dropdown`.

Warstwa łapiąca zamyka menu na lewy i prawy przycisk oraz pochłania kółko, więc pod otwartym menu skala nie reaguje.

Rozważone: natywne menu przez `muda` (na Linuksie wymagałoby GTK, a program używa tam własnego paska menu) i warstwa w oknie głównym (nie działałaby w osobnym oknie Band Map bez drugiej ścieżki).

### D5. Zamykanie

- Wybór polecenia i warstwa łapiąca czyszczą stan menu.
- Esc: gałąź w `on_event` przed obsługą CW i czyszczeniem New QSO, ale po dialogu operatora i Cabrillo. Działa tylko w oknie, w którym jest Band Mapa: głównym w trybie jednookienkowym albo jej własnym w wielookienkowym.
- `after_update` zamyka menu, gdy okno Band Map jest zamknięte, log jest zamknięty albo skali nie ma (częstotliwość nieznana lub poza pasmami).

### D6. Bez wpisów w Dzienniku

Czyszczenie zmienia tylko widok jednego okna, tak jak filtr pasm Clustera albo rozpiętość skali, które też nie mają wpisów. Nie usuwa danych, nie dotyczy sieci, logu ani urządzeń i nie może się nie udać.

## Risks / Trade-offs

- [Czyszczenia nie da się cofnąć] → Spoty zostają w oknie Cluster, a aktywne stacje wracają z następnym spotem.
- [W trybie jednookienkowym kliknięcie w inną ramkę nie zamyka menu Band Mapy] → Menu zostaje w swojej ramce i nie blokuje reszty programu; zamyka je Esc albo kliknięcie w Band Mapie.
- [Zmniejszenie okna przy otwartym menu może je przyciąć] → Miejsce jest liczone przy otwarciu; ponowne otwarcie układa menu od nowa.
- [`sh/dx` po czyszczeniu pokaże stacje, których wcześniej nie było na liście, także sprzed kilkunastu minut] → Zamierzone: to nowe dla programu spoty, o które operator poprosił.
- [`add-station-presence` też zmienia `bandmap.rs`] → Zmiany dotyczą innych miejsc (lewa strona skali), a wymagania się nie pokrywają.
