# Design: przejście na iced i ramki dokowane

## Context

Motywacja w `proposal.md`. Stan wyjściowy:

- `crates/app` (eframe/egui 0.38) ma warstwę okien niezależną od miejsca wyświetlania (`windows.rs`, design `add-workspace` D1): okno to zawartość, a tryb decyduje, czy jest podoknem `egui::Window`, czy viewportem. Stan okien (wpisany znak, filtry) należy do aplikacji.
- Moduły bez UI: `i18n.rs` (Fluent, makro `tr!`), `fields.rs`, `listview.rs` (wiersze, filtry, sortowanie), `worldmap.rs` (kontury z `crates/mapdata`). `settings.rs` i `windows.rs` używają typów `egui::{Rect, Vec2}`. Ustawienia zapisuje eframe w swoim magazynie (`app.ron`, klucz `SETTINGS_KEY`).
- Spike `spikes/iced-app` (iced 0.14) ma pełną funkcjonalność obu trybów, przy czym tryb jednookienkowy to emulowane MDI. Wnioski ze spike'a, które wpływają na decyzje niżej:
  - `iced::daemon` z widokiem zależnym od identyfikatora okna obsługuje oba tryby jednym stanem aplikacji.
  - `text_input` nie obsługuje Tab, a Esc tylko zdejmuje fokus; skróty trzeba obsłużyć w subskrypcji zdarzeń.
  - Pola, przyciski i listy domyślnie mają ostre rogi; potrzebny moduł stylów.
  - Takt co sekundę (zapis ustawień, odświeżenie mapy) dawał 3–4% CPU w bezczynności.
  - Okno główne po przełączeniu trybu zmienia rozmiar z opóźnieniem; układ trzeba odtwarzać dopiero po ustaleniu rozmiaru.
  - Nadpisanie pliku programu w pakiecie `.app` w miejscu kończy się SIGKILL przy starcie (podpis w pamięci jądra).

## Goals / Non-Goals

**Goals:**

- Te same zachowania co wersja egui (specyfikacje poza zmienionymi w tej zmianie), z tymi samymi danymi logu i tłumaczeniami.
- Brak zużycia procesora w bezczynności (cel z `add-workspace`), także przy otwartej Mapie.
- Lista 100 000 QSO bez utraty płynności i z pamięcią nie większą niż w wersji egui.
- Warstwa okien nadal niezależna od trybu: nowe okno (Cluster, Band Map) dodaje tylko zawartość.

**Non-Goals:**

- Dostępność dla czytników ekranu (odłożona, patrz Risks).
- Zakładki w ramkach, zmiana szerokości kolumn tabeli, nazwane układy.
- Sprawdzenie na Windows i Linuksie (zmiana `add-platforms`).

## Decisions

### D1. Jeden stan, wiele okien: `iced::daemon`

Program to `iced::daemon` (bez okna otwieranego automatycznie). Stan `App` jest jeden dla wszystkich okien systemowych; `view(window::Id)` wybiera, co narysować: okno główne (ramki albo New QSO) lub zawartość danego okna systemowego. Zawartość każdego okna (`contents(WindowKind)`) jest ta sama w ramce, oknie dialogowym i oknie systemowym, więc przełączenie trybu nie gubi stanu.

Alternatywa: `iced::application` z jednym oknem i osobny proces albo osobne `application` na okno. Odrzucone: tryb wielookienkowy wymaga wspólnego stanu.

Odpowiedzi rdzenia (`Service`) budzą pętlę przez kanał (`futures::channel::mpsc`), z którego subskrypcja tworzy wiadomość `Wake`; ten sam kanał obsługuje zdarzenia menu `muda`. Tak jak w spike'u.

### D2. Ramki dokowane na `pane_grid`

Tryb jednookienkowy używa wbudowanego widżetu `pane_grid`: drzewo podziałów (oś, proporcja) z liśćmi `WindowKind`. Widżet daje przesuwanie granic (`on_resize`), przeciąganie ramki za tytuł i upuszczanie na krawędź innej ramki (`on_drag`, cel `Region::Edge`) wraz z podświetleniem miejsca upuszczenia (styl `hovered_region`). Przeciągnięcie na środek innej ramki (`Region::Center`) zamienia ramki miejscami.

```
 +----------------------------------------------+
 | New QSO                                      |
 +----------------------------+-----------------+
 | Log                        | Mapa            |
 |                            +-----------------+
 |                            | Last QSO        |
 +----------------------------+-----------------+
 | pasek stanu                                  |
 +----------------------------------------------+
```

Układ domyślny (pierwsze uruchomienie, brak zapisu): jak na rysunku, New QSO na 25% wysokości, Log na 60% szerokości, Mapa nad Last QSO w proporcji 60:40.

Ponowne otwarcie (wymaganie „Ponowne otwarcie ramki”): przy zamknięciu ramki program zapamiętuje jej sąsiada w drzewie, oś i stronę. Przy otwarciu, jeśli sąsiad nadal jest ramką, dzieli go po tej samej stronie i w tej samej proporcji; w przeciwnym razie dzieli całe drzewo przy dolnej krawędzi (Log, Last QSO, New QSO) albo prawej (Mapa). Pierwsza ramka w pustym drzewie wypełnia całość.

Ramka ma pasek tytułu (za niego się ją przeciąga) z przyciskiem zamknięcia. Minimalny rozmiar ramki 120×80 px; `pane_grid` nie pozwala zejść niżej przy przesuwaniu granic.

Alternatywy:

- **Własne MDI** (spike): odrzucone przez użytkownika.
- **Stałe panele z przesuwanymi granicami** (jak w `add-log-core`): bez przestawiania ramek; odrzucone przez użytkownika.
- **Biblioteka dokowania z zakładkami dla iced**: brak dojrzałej dla 0.14; zakładki poza zakresem.

### D3. Okna dialogowe nad ramkami

Ustawienia, Edycja QSO, okno operatora, informacje o logu oraz okna potwierdzeń (edytor Profilu QSO, usuwanie, przywracanie) w trybie jednookienkowym są nakładką na okno główne: przyciemnione tło (`opaque`, kliknięcie obok nic nie robi) i karta pośrodku z tytułem i przyciskiem zamknięcia. Esc zamyka okno dialogowe, o ile nie ma otwartego okna potwierdzenia nad nim. Okna dialogowe mogą być na sobie (np. edytor Profilu QSO nad Ustawieniami); kolejność jest stała: Ustawienia, Edycja QSO, edytor profilu, potwierdzenia, operator.

Warstwy nakładek są zawsze obecne w drzewie widżetów (najwyżej puste), żeby pojawienie się dialogu nie przebudowywało drzewa i nie kasowało stanu ramek pod spodem (fokus, przewinięcie). Wniosek ze spike'a.

W trybie wielookienkowym Ustawienia i Edycja QSO są osobnymi oknami systemowymi (bez zmian), a okna potwierdzeń są nakładkami w oknie, z którego je otwarto.

Alternatywa: Ustawienia jako ramka. Odrzucona przez użytkownika.

### D4. Tryb wielookienkowy

Bez zmian w zachowaniu względem `add-workspace`: okno główne to New QSO z paskiem stanu, pozostałe okna przez `window::open`. Położenie i rozmiar z `window::Event::{Moved, Resized}`. Przy przełączeniu trybu okno główne zmienia rozmiar i położenie na zapisane dla nowego trybu; przez 700 ms po tym program ignoruje zdarzenia ruchu okna głównego i nie odtwarza układu, a potem odtwarza go raz (wniosek ze spike'a: inaczej zapisuje się stary, mały rozmiar).

### D5. Ustawienia lokalne w pliku RON

Ustawienia kopii programu zapisujemy sami do `<katalog danych>/hlog/settings.ron` (`dirs::data_dir()`, na macOS `~/Library/Application Support/hlog/`). Zapis przy zmianie: po każdej wiadomości program porównuje ustawienia z ostatnio zapisanymi i zapisuje tylko różnicę, z opóźnieniem 500 ms przy przeciąganiu granic i okien (bez zapisu przy każdym ruchu myszy). Zapis atomowy: plik tymczasowy i zmiana nazwy.

Format: `Settings` w wersji 3. `single_layout` zawiera drzewo ramek (D2) zamiast prostokątów, `multi_layout` prostokąty okien jak dotąd. Własny typ prostokąta z polami `min`/`max` zgodnymi z zapisem `emath`, więc `settings.rs` i `windows.rs` tracą zależność od egui bez zmiany zapisu `multi_layout`.

Import: gdy `settings.ron` nie istnieje, a istnieje `app.ron` eframe, program czyta z niego ustawienia (klucz `SETTINGS_KEY`) i przenosi język, tryb okien, multi-op, nazwę stanowiska, ostatni log i układ trybu wielookienkowego. Układu podokien MDI nie przenosi (inny model); tryb jednookienkowy startuje z układem domyślnym. Plik `app.ron` zostaje nietknięty.

### D6. Bezczynność bez taktu

Program nie ma stałego taktu. Pętlę budzą tylko: zdarzenia okien i wejścia, kanał `Wake` (rdzeń, menu) oraz:

- odświeżenie terminatora: subskrypcja `time::every(60 s)` aktywna tylko wtedy, gdy okno Mapa jest otwarte;
- opóźniony zapis ustawień (D5): jednorazowe zadanie po 500 ms;
- ustalanie rozmiaru po przełączeniu trybu (D4): jednorazowe zadanie po 700 ms.

Mapa rysowana na `canvas` z pamięcią (`canvas::Cache`) unieważnianą tylko przy zmianie pozycji, rozmiaru albo minuty terminatora. Kryterium: 0% CPU w bezczynności w Monitorze aktywności przy otwartych wszystkich ramkach.

### D7. Tabela QSO

Iced nie ma tabeli. Tabela to nagłówek (przyciski sortowania ze strzałką) i przewijana lista, która buduje tylko widoczne wiersze (stała wysokość wiersza, odstępy nad i pod), więc koszt nie zależy od liczby QSO. Kolumny mają stałe szerokości; całość jest przewijana także w poziomie. Wiersz: jedno kliknięcie zaznacza, dwa otwierają Edycję QSO. Nadpisane pola wyróżnione kolorem, znak pogrubiony. Dane i filtrowanie z `listview.rs` bez zmian.

### D8. Menu programu

- **macOS**: natywne menu `muda` jak dotąd (`menu_macos.rs`), instalowane po otwarciu pierwszego okna. Zdarzenia przez kanał `Wake`.
- **Windows, Linux**: iced nie ma paska menu. Własny pasek menu w oknie głównym: przyciski menu, a po kliknięciu lista poleceń jako nakładka (`stack`), zamykana kliknięciem obok albo Esc. Te same polecenia (`Command`) co na macOS, ze skrótami w etykietach.
- **Skróty** (Cmd/Ctrl+O dla operatora i pozostałe z menu): na macOS akceleratory `muda`; na Windows i Linuksie obsługa w subskrypcji zdarzeń klawiatury.

### D9. Klawiatura w New QSO

Tab i Shift+Tab: subskrypcja zdarzeń (`event::listen_raw`) przesuwa fokus (`focus_next`, `focus_previous`), gdy zdarzenia nie przechwycił widżet. Enter: `on_submit` pól. Esc: `text_input` zdejmuje fokus i przechwytuje zdarzenie; program czyści wtedy pola łączności, jeśli fokus był w New QSO. Ponieważ iced nie udostępnia, które pole ma fokus, program śledzi go sam: pole New QSO, w którym ostatnio coś wpisano albo kliknięto, oznacza „fokus w New QSO”, a kliknięcie w innej ramce go kasuje. Po zapisie fokus wraca do pola znaku (`focus(id)`).

### D10. Wygląd

Motyw iced zgodny z trybem jasnym albo ciemnym systemu. Krój interfejsu: systemowy bezszeryfowy, pogrubienie z tej samej rodziny. Moduł stylów z zaokrąglonymi rogami (przyciski, pola, listy 6 px, okna dialogowe 10 px), kolory z motywu.

### D11. Struktura kodu

```
 crates/app/src/
   main.rs        start daemona, moduły
   app.rs         stan App, update, subskrypcje, warstwa okien systemowych
   state.rs       stan logu i okien bez UI (dawniej część app.rs egui)
   dock.rs        drzewo ramek: domyślny układ, zamykanie/otwieranie, zapis (D2)
   ui/            widoki: okno główne, New QSO, Log, Last QSO, Ustawienia,
                  Edycja QSO, okna dialogowe, pasek stanu, pasek menu (Win/Linux)
   table.rs       tabela QSO (D7)
   map.rs         Mapa na canvas
   style.rs       style (D10)
   store.rs       zapis i import ustawień (D5)
   i18n.rs, fields.rs, listview.rs, worldmap.rs, settings.rs, windows.rs (bez egui)
   menu_macos.rs
```

Kod spike'a jest punktem wyjścia, ale MDI (`zstack.rs`, przeciąganie i zmiana rozmiaru podokien) nie przechodzi do programu.

## Risks / Trade-offs

- [Brak dostępności w iced 0.14: VoiceOver, NVDA i Orca nie widzą kontrolek] → Decyzja użytkownika: odłożone. Zapis w specyfikacji zdjęty (`map-view`), zadanie 2.2 `add-platforms` wstrzymane. Powrót do tematu, gdy iced wyda wersję z AccessKit; do tego czasu kod trzyma etykiety i nazwy pól w tłumaczeniach, żeby dało się je podpiąć.
- [Własny śledzony fokus (D9) może się rozjechać z faktycznym, np. po kliknięciu w puste miejsce ramki] → Esc czyści tylko pola łączności, więc pomyłka nie traci danych zapisanych; test ręczny scenariuszy z `qso-entry`.
- [`pane_grid` przy bardzo małym oknie głównym ściska ramki] → minimalny rozmiar okna głównego 640×400 w trybie jednookienkowym i minimalny rozmiar ramki.
- [iced 0.x zmienia API między wersjami] → wersja przypięta w `Cargo.lock`; aktualizacje jako osobne zadania.
- [Własny pasek menu na Windows i Linuksie odbiega od natywnego wyglądu] → akceptowane; sprawdzenie w `add-platforms`.
- [Okna systemowe na Waylandzie nie dają ustawić położenia] → bez zmian względem egui (`add-platforms`, D2 `add-log-core`).
- [Nadpisanie pliku w pakiecie `.app` kończy się SIGKILL] → pakowanie przez `cargo-packager`, które tworzy pakiet od nowa; przy ręcznym kopiowaniu usuwać plik przed kopiowaniem.

## Migration Plan

1. Zmiana w gałęzi; wersja egui zostaje w historii git.
2. Pierwsze uruchomienie nowej wersji importuje ustawienia z `app.ron` (D5); `app.ron` zostaje, więc powrót do poprzedniej wersji działa z jej ustawieniami.
3. Logi (`.hlog`) bez zmian formatu; obie wersje otwierają te same pliki.
4. Wycofanie: powrót do poprzedniego commitu.
