# Design

## Context

Motywacja: proposal.md, „Why”. Stan po `add-qso-table-columns`:

- `table_in` (`table.rs`) składa listę widocznych kolumn, bierze ich `base_width` i liczy szerokości przez `fit_widths(&base, available)`. Tych samych szerokości używają nagłówek i wiersze. `fit_widths` jest wspólna z tabelami spotów i DX-pedycji.
- Nagłówek jest w poziomym `scrollable`. `HeaderArea` (`column_menu.rs`) opakowuje całą tabelę z zewnątrz i obsługuje tylko prawy przycisk.
- Nagłówek kolumny w Log to `button`, który sortuje po puszczeniu przycisku naciśniętego nad nim. Tekst zaczyna się 4 px od krawędzi komórki.
- `QsoColumns` w ustawieniach ma zbiory nazw `log` i `last_qso`. `save_if_changed` porównuje ustawienia i zapisuje plik, gdy się zmieniły.
- iced 0.14 nie ma zmiany szerokości kolumn. `scrollable` przekazuje zawartości ruch i puszczenie przycisku także wtedy, gdy kursor jest poza nim, a kursor `ResizingColumn` jest dostępny.

## Goals / Non-Goals

**Goals:**
- Jedno miejsce liczenia szerokości, wspólne dla nagłówka i wierszy.
- Plik ustawień nie jest zapisywany przy każdym ruchu myszy.
- Tabele spotów i DX-pedycji działają bez zmian.

**Non-Goals:**
- Ogólny widżet tabeli dla całego programu.

## Decisions

### D1. Szerokości w ustawieniach

`QsoColumns` dostaje pola `log_widths` i `last_qso_widths`: `BTreeMap<String, f32>` z nazwą z `Column::name` i szerokością w pikselach, zaokrągloną do całych. Mapa ma tylko kolumny ustawione ręcznie, więc zmiana szerokości podstawowych w nowej wersji działa dla pozostałych. `QsoColumns` traci przez `f32` derywację `Eq`; `Settings` i tak ma tylko `PartialEq`.

`f32`, a nie typ całkowity, bo ujemna, ułamkowa albo za duża liczba w polu całkowitym unieważniłaby cały plik ustawień. `Settings::upgraded` usuwa nieznane nazwy oraz wartości nieskończone, `NaN` i spoza 40–1000, z wpisami WARN podanymi w specyfikacji. Wersja formatu ustawień się nie zmienia.

Dostęp z reszty programu tylko przez metody: odczyt szerokości, ustawienie (z ograniczeniem do granic) i usunięcie. `has_default_columns` i `reset_columns` obejmują też szerokości, więc menu kolumn nie wymaga osobnej logiki.

Alternatywa: jedna mapa „kolumna → widoczność i szerokość”. Zmieniałaby format wyboru kolumn i wymagała wpisów dla kolumn ukrytych.

### D2. Podział miejsca

Nowa funkcja w `table.rs` dostaje dla każdej kolumny szerokość podstawową i opcjonalną stałą. Kolumny stałe zachowują swoją szerokość, a pozostałe przechodzą przez `fit_widths` z miejscem pomniejszonym o sumę stałych. `fit_widths` się nie zmienia.

Gdy wszystkie kolumny są stałe i węższe niż okno, nagłówek i wiersze mają szerokość okna, a za ostatnią kolumną jest puste tło. Rozciąganie ostatniej kolumny złamałoby zasadę, że ręczna szerokość się nie zmienia.

O przewijaniu w poziomie i miejscu na pasek pionowy decyduje suma szerokości stałych i podstawowych, a nie samych podstawowych jak dziś.

### D3. Szerokości w trakcie przeciągania

`App` ma pole ze stanem przeciągania, niezapisywane: tabela, kolumna, bieżąca szerokość i szerokości kolumn na lewo z chwili chwycenia. `table_in` traktuje je jako stałe, więc lewa strona stoi, krawędź jest dokładnie pod kursorem, a wolne miejsce oddają albo zabierają kolumny po prawej. Puszczenie przycisku zapisuje szerokość jednej kolumny w ustawieniach i kasuje ten stan.

Po puszczeniu kolumny bez ręcznej szerokości na lewo znów biorą udział w podziale, więc w szerokim oknie krawędź może się nieco przesunąć. W oknie z przewijaniem nic się nie przesuwa.

Alternatywy:
- Zwykły podział także w trakcie przeciągania: krawędź zostaje w tyle za kursorem, bo kolumny po lewej jednocześnie się zwężają.
- Ustalenie na stałe także kolumn po lewej: bez przesunięcia po puszczeniu, ale jedno przeciągnięcie blokuje kilka kolumn, których użytkownik nie ruszał.

### D4. Uchwyty w nagłówku

Nowy widżet opakowuje sam wiersz nagłówka, wewnątrz poziomego przewijania, więc krawędzie wynikają wprost z listy szerokości. Strefa chwytu to 4 px po obu stronach prawej krawędzi każdej kolumny; przy ostatniej tylko po lewej stronie, jeśli dalej kończy się tabela. Strefy sąsiednich krawędzi nie zachodzą na siebie, bo kolumna ma co najmniej 40 px.

Widżet sprawdza zdarzenie przed zawartością. Naciśnięcie lewego przycisku w strefie przechwytuje, więc przycisk sortowania pod spodem go nie dostaje. Prawy przycisk obsługuje wcześniej `HeaderArea`, bez zmian.

Stan widżetu (chwycona kolumna, początkowa szerokość i położenie kursora) jest w drzewie iced. Po chwyceniu położenie pochodzi ze zdarzenia `CursorMoved`, we współrzędnych okna, więc przeciąganie działa poza nagłówkiem i poza oknem. Przeciąganie zaczyna się po ruchu o 3 px; bez niego puszczenie przycisku nic nie zmienia. W trakcie przeciągania ruch i puszczenie są przechwytywane.

Dwuklik rozpoznaje `mouse::Click` z iced, jak w polach tekstowych; liczy się tylko drugi klik na tej samej krawędzi. Kursor `ResizingColumn` widać nad strefą i przez całe przeciąganie.

Alternatywa: rozszerzyć `HeaderArea`. Jest poza przewijaniem, więc musiałaby znać przesunięcie w poziomie, którego program dziś nie śledzi.

### D5. Przerwane przeciąganie

`App` kasuje stan przeciągania w tych samych miejscach co otwarte menu kolumn: przy zamknięciu okna z tabelą, zmianie trybu okien oraz otwarciu i zamknięciu logu. Kasuje go też przy zmianie trybu Standard/Contest, bo zmienia się lista kolumn. Szerokość z przerwanego przeciągania nie jest zapisywana.

### D6. Dziennik

Zmiana szerokości dotyczy tylko wyglądu, więc nie ma wpisu, tak jak wybór kolumn. Wpisy WARN dotyczą tylko błędnych wartości w pliku ustawień (D1).

## Risks / Trade-offs

- [Krawędź przesuwa się po puszczeniu przycisku w szerokim oknie] → Świadomy wybór (D3); sprawdzenie ręczne, czy nie przeszkadza.
- [Strefa chwytu zabiera 4 px z początku i końca nagłówka, więc klik blisko krawędzi nie sortuje] → Tekst nagłówka zaczyna się dopiero za strefą, a kształt kursora pokazuje różnicę.
- [Przeciąganie przelicza widok przy każdym ruchu myszy] → Powstają tylko widoczne wiersze; sprawdzenie na logu ze 100 000 QSO.
- [Delta zmienia wymaganie „Przywracanie domyślnych kolumn”, którego nie ma jeszcze w głównej specyfikacji] → `add-qso-table-columns` musi być zarchiwizowana przed tą zmianą.
