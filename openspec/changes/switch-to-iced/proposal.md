# Propozycja: przejście na iced i ramki dokowane

## Why

Porównanie trzech wersji interfejsu (egui w `crates/app`, spike Qt w `spikes/qt-app`, spike iced w `spikes/iced-app`) wypadło na korzyść iced. Iced zostaje w Ruście, korzysta z tego samego rdzenia i tłumaczeń, a jego model (stan, wiadomości, widok) dobrze pasuje do okien niezależnych od miejsca wyświetlania. Jednocześnie podokna nakładające się na siebie (MDI) w trybie jednookienkowym okazały się niewygodne: użytkownik woli ramki ułożone obok siebie i przestawiane jak w IDE.

## What Changes

- **BREAKING** Interfejs programu (`crates/app`) przechodzi z eframe/egui na iced 0.14. Rdzeń (`crates/core`), dane mapy (`crates/mapdata`), tłumaczenia `.ftl`, format logu i format plików logu się nie zmieniają.
- **BREAKING** Tryb jednookienkowy: zamiast podokien MDI okno główne dzielą **ramki dokowane** ułożone obok siebie, bez nakładania. Ramkę można przeciągnąć za tytuł na krawędź innej ramki; tamta dzieli się na pół, a przeciągana przykleja się w tym miejscu. Granice między ramkami przesuwa się myszą. Zakładek (kilku ramek w jednym miejscu) nie ma.
- **Ustawienia i Edycja QSO** w trybie jednookienkowym otwierają się jako okno dialogowe nad ramkami, a nie jako ramka.
- Tryb wielookienkowy bez zmian w zachowaniu: każde okno jest osobnym oknem systemowym, okno główne to New QSO.
- Układ ramek (które są otwarte, jak są ułożone i w jakich proporcjach) zapamiętywany lokalnie, osobno od układu okien trybu wielookienkowego.
- **BREAKING** Dostępność dla czytników ekranu odłożona: iced 0.14 nie udostępnia drzewa dostępności, więc VoiceOver, NVDA i Orca nie widzą kontrolek. Wymaganie, by azymut na Mapie był dostępny dla czytnika, zostaje zdjęte do czasu, aż iced dostanie obsługę AccessKit. Sprawdzenie czytnikami w zmianie `add-platforms` zostaje wstrzymane.
- Zapisany układ okien z wersji egui (magazyn eframe) nie jest przenoszony: po aktualizacji program startuje z układem domyślnym. Ustawienia kopii programu (język, tryb okien, multi-op, nazwa stanowiska, ostatni log) są przenoszone.
- Poza zakresem: zakładki w ramkach, zmiana szerokości kolumn tabeli myszą, nazwane układy okien.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `workspace-windows`: tryb jednookienkowy z ramkami dokowanymi zamiast podokien MDI; okno Ustawień w tym trybie jako okno dialogowe; zapamiętanie układu ramek.
- `log-view`: Edycja QSO w trybie jednookienkowym jako okno dialogowe nad ramkami.
- `map-view`: okno Mapa zapamiętuje miejsce w układzie ramek; zdjęte wymaganie dostępności tekstu azymutu dla czytnika ekranu.

## Impact

- **Kod aplikacji** (`crates/app`): nowa warstwa widoków w iced (okno główne, ramki `pane_grid`, okna systemowe, okna dialogowe, tabela z wirtualizacją wierszy, Mapa na `canvas`). Moduły bez UI zostają: tłumaczenia (`i18n.rs`), pola (`fields.rs`), filtrowanie listy (`listview.rs`), mapa świata (`worldmap.rs`); ustawienia (`settings.rs`) i warstwa okien (`windows.rs`) tracą zależność od typów egui. Punktem wyjścia jest kod spike'a `spikes/iced-app`.
- **Zależności**: usunięte `eframe` i `egui_extras`; dodane `iced` 0.14 (funkcje `canvas`, `tokio`, `advanced`), `ron` i `dirs` do zapisu ustawień. `muda` (menu macOS) i `rfd` (okna plików) zostają.
- **Ustawienia lokalne**: nowy plik RON w katalogu danych programu zamiast magazynu eframe; jednorazowy import ustawień z pliku eframe.
- **Zmiana `add-platforms`**: zadanie 2.2 (NVDA, Orca) wstrzymane; CI na Linuksie potrzebuje bibliotek systemowych iced (winit, wgpu) zamiast eframe, czyli praktycznie tych samych.
- **Specyfikacje**: zmiany w `workspace-windows`, `log-view` i `map-view`. Pozostałe zachowania (wpis QSO, Profile QSO, operator, Log, tłumaczenia) bez zmian.
