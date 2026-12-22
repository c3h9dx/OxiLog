# Projekt techniczny: propagacja, odbiór i lokatory graniczne w formularzach

## Context

- Sześć pól jest w kolumnach `qso` i w `model::Propagation`. `NewQso` już je przyjmuje, a `validate_prop` sprawdza każde osobno, ale New QSO wysyła `prop: Default::default()`.
- `QsoEdit` i `UPDATE` w `store.rs` obejmują tylko `prop_mode` i `sat_name`.
- Zgodność `FREQ_RX` z `BAND_RX` i `VUCC_GRIDS` z `GRIDSQUARE` sprawdza tylko import (`adif::to_qso`).
- Pola stacji opisuje jedna lista `STATION_FIELDS`. Sterują nią odczyt i zapis, edytor profilu, sekcja danych stacji, import, eksport i dopasowanie Auto. `my_vucc_grids` jest poza tą listą.
- `StationValues::set` normalizuje wielkość liter i typ, ale nie zna reguł treści.
- `Entry::clear_contact` działa po zapisie QSO, po Esc i na początku `apply_spot`.
- Lista wyboru (`pick_list`) w iced 0.14 nie przyjmuje fokusu, więc Tab ją pomija.

## Goals / Non-Goals

**Goals:**
- Te same reguły poprawności w New QSO, Edycji QSO i imporcie, w jednym miejscu rdzenia.
- `my_vucc_grids` bez osobnych ścieżek w kodzie: zwykłe pole z listy pól stacji.

**Non-Goals:**
- Blokowanie zapisu przy SAT bez nazwy satelity albo odwrotnie. Zostaje zasada z `add-vucc-award` D9: pola są niezależne, a niepełne QSO odrzuca wysyłka do LoTW.
- Sprawdzanie zgodności wartości z różnych źródeł, np. lokatora nadpisanego w QSO z listą z profilu.
- Walidacja formatu własnego lokatora w profilu. Dziś jej nie ma i ta zmiana jej nie dodaje.

## Decisions

### D1. `my_vucc_grids` jako pole stacji

Decyzja użytkownika: własne lokatory graniczne działają jak własny lokator. Do `STATION_FIELDS` dochodzi po `my_grid` pole chronione, zapisywane wielkimi literami (`p(up("my_vucc_grids", "MY_VUCC_GRIDS"))`). Wynika z tego:

- kolumna w `qso_profile` w `0001_init.sql`; kolumna w `qso` zostaje;
- `COALESCE(q.my_vucc_grids, p.my_vucc_grids)` w widoku w `0008_adif_extra.sql`, jedynym, który ma tę kolumnę;
- `my_vucc_grids` znika z `Propagation`, a `VuccRow` bierze je z wartości efektywnych pól stacji;
- osobny zapis i odczyt w `store.rs` oraz osobne `push` w `adif/map.rs` znikają, bo robi to pętla po polach stacji. Pozostawione dałyby podwójną kolumnę w `INSERT` i podwójny tag w eksporcie;
- edytor profilu, dane stacji w obu oknach, przywracanie danych z profilu i obie ścieżki usuwania profilu działają bez osobnego kodu;
- klucz dopasowania Auto ma 14 pól.

Skutek uboczny Auto: ta sama stacja raz z `MY_VUCC_GRIDS`, a raz bez, da dwa profile. Tak samo działają dziś referencje SOTA czy POTA.

Odrzucone: pole edytowane w każdym QSO, bo opisuje położenie własnej stacji, a nie łączność.

### D2. Reguły list granicznych i danych odbioru

Wszystkie reguły są w rdzeniu:

| Reguła | Miejsce |
|---|---|
| format listy własnej (`parse_grid_list`) i jej zapis kanoniczny | `values::normalize` dla kolumny `my_vucc_grids` |
| lista własna zawiera `my_grid` (`list_allows`) | `validate_profile` |
| lista korespondenta zawiera `grid` | `validate_qso` |
| `freq_rx` nie leży w innym znanym paśmie niż `band_rx` | `validate_qso` |

`normalize` obejmuje profil, nadpisanie w QSO bez profilu i import. Import sprawdza listę własną wcześniej, w `to_qso`: niepoprawną albo sprzeczną z `MY_GRIDSQUARE` odkłada do pól dodatkowych, więc rekord nie jest odrzucany.

Częstotliwość odbioru poza wszystkimi pasmami jest dozwolona, tak jak przy imporcie. Inaczej QSO z importu nie dałoby się zapisać po zmianie innego pola.

Potrzebne są trzy nowe rodzaje błędu: niepoprawna lista graniczna, lista bez lokatora i częstotliwość spoza podanego pasma. Obecne `NotAGrid` podpowiada pojedynczy lokator, więc przy liście wprowadzałoby w błąd.

Formularz Edycji QSO wysyła nadpisania stacji dopiero po zapisie QSO i zamknięciu okna. Wartości nadpisań muszą więc przejść przez `StationValues::set` przed wysłaniem czegokolwiek. Inaczej błędna lista w QSO bez profilu zapisałaby połowę zmian.

### D3. Edycja QSO

`QsoEdit` dostaje `band_rx`, `freq_rx` i `vucc_grids`. Pola są po satelicie, w kolejności: częstotliwość odbioru, pasmo odbioru, lokatory graniczne. Częstotliwość jest w kHz, jak nadawania. Edycja nie ustawia pasma z częstotliwości, tak jak dziś dla nadawania.

Zmienione pole dopisuje swój tag do `drop_fields`. `contact_changed` się nie zmienia, bo Club Log tych pól nie dostaje.

### D4. Sekcja w New QSO

Sekcja „Propagacja i odbiór” jest między referencjami a danymi stacji. Domyślnie jest zwinięta, bo większość łączności jej nie potrzebuje. Przełącznik działa jak `show_station`: przetrwa zapis, ale nie jest ustawieniem programu.

- Propagacja ma pole tekstowe na kod i obok listę wyboru z opisami. Obie kontrolki zmieniają tę samą wartość. Samo pole nie pokazuje dostępnych kodów, a sama lista łamie wymaganie „Wpis QSO z klawiatury”.
- Nagłówek zwiniętej sekcji wymienia niepuste wartości, np. „SAT · RS-44 · 435640 kHz · 70CM”. Wartości zostają po zapisie, więc bez tego łatwo oznaczyć zwykłe QSO jako satelitarne.
- Częstotliwość odbioru ustawia pasmo odbioru tą samą regułą co `set_freq`.

### D5. Co zostaje, a co się czyści

| Zdarzenie | Propagacja, satelita, częstotliwość i pasmo odbioru | Lokatory graniczne korespondenta |
|---|---|---|
| Zapis QSO, Esc | zostają (decyzja użytkownika) | czyszczone |
| Spot z okna Cluster albo Bandmapa | czyszczone | czyszczone |
| Przełączenie na Contest | zostają w formularzu, nie trafiają do QSO | zostają w formularzu, nie trafiają do QSO |

Spot opisuje inną łączność i zmienia częstotliwość, więc zachowane SAT byłoby prawie zawsze błędem. W Contest pól nie widać, dlatego `submit_qso` przy aktywnych zawodach zapisuje puste `Propagation`.

### D6. Dziennik

Zmiana nie dodaje nowych rodzajów działań. Odmowa zapisu w New QSO daje wpis ERROR przez istniejące `Core::error`, a różnica `MY_VUCC_GRIDS` przy imporcie i w WSJT-X istniejące wpisy WARN, które biorą nazwy z listy pól stacji.

### D7. Podział z `add-vucc-qth-scope`

Decyzja użytkownika: edycja pól kwalifikacji przechodzi tutaj, a tam zostaje zakres QTH. Klucz pozycji w zakresie QTH korzysta z efektywnego `my_vucc_grids`.

## Risks / Trade-offs

- [Zachowana propagacja trafi do zwykłego QSO] → Podsumowanie w nagłówku sekcji i czyszczenie po spocie. Ręczna zmiana pasma jej nie czyści.
- [Rekord z innym `MY_GRIDSQUARE` i bez `MY_VUCC_GRIDS`, importowany do profilu z listą graniczną, odziedziczy listę niezgodną ze swoim lokatorem] → Ta sama zasada co dla pozostałych pól. Różnicę lokatora pokazuje WARN, a Auto tego problemu nie ma.
- [QSO, w którym lokator zmieniono wcześniej na niezgodny z listą graniczną, nie zapisze się bez poprawki] → Komunikat wskazuje listę, a jej pole jest teraz w formularzu.
- [Logi deweloperskie bez kolumny w `qso_profile` przestaną działać] → Zasada projektu przed pierwszym wydaniem: eksport ADIF starą wersją programu, nowy log i import.
