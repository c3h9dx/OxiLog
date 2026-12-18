# Design

## Context

- **Tabela spotów** (`cluster_view.rs`, `spot_table`): stałe szerokości `WIDTHS` (8 kolumn, 798 px), nagłówek i wiersze o szerokości `Length::Fixed(total)` w przewijaniu poziomym, wiersze wirtualizowane (`TableId::Spots`). To ten sam układ co tabela QSO przed zmianą `fit-log-table-width`. Ta zmiana proponuje funkcję `column_widths(available)` dla 12 kolumn tabeli QSO; nie jest jeszcze wdrożona.
- **Spot** (`hlog-core`, `spot.rs`): nie wie, z którego serwera przyszedł. `SpotList::add` pomija spot, który jest powtórzeniem (`is_duplicate`: ten sam znak, zgłaszający i czas, różnica częstotliwości do 1 kHz).
- **Konsola** (`app.rs`, `on_cluster`): jedna `Console` (500 linii) na wszystkie serwery, każda linia z prefiksem `[nazwa]`. Pole wyboru celu (`console_target`) pokazuje tylko połączone serwery. Po rozłączeniu wybranego serwera cel przechodzi na inny połączony.
- **Specyfikacja `dx-cluster`:** jest jeszcze w zmianie `add-dx-cluster` (proposal.md, Impact).

## Goals / Non-Goals

**Goals:**
- Jedna funkcja rozdzielania szerokości dla tabeli QSO i tabeli spotów.
- Źródło spotu i historia konsoli przypisane do numeru serwera (`ClusterServer.id`), więc zmiana nazwy serwera w Ustawieniach od razu zmienia to, co widać.

**Non-Goals:**
- Wspólny widżet tabeli dla Log i Cluster. Tabele różnią się wierszami, zaznaczeniem i obsługą kliknięć; wspólna jest tylko szerokość.

## Decisions

### D1. Wspólna funkcja szerokości kolumn

`table::fit_widths(base: &[f32], available: f32) -> Vec<f32>` uogólnia `column_widths` z `fit-log-table-width` (D2 tamtej zmiany) na dowolną liczbę kolumn.
- Gdy `available` nie przekracza sumy `base`, zwraca `base`.
- W przeciwnym razie mnoży każdą szerokość przez `available / suma`, a resztę z zaokrągleń dodaje do ostatniej kolumny.

Tabela spotów jest owinięta w `responsive` tak jak tabela QSO (D1 tamtej zmiany), z odjętą szerokością pionowego paska przewijania.

Kolejność wdrożenia:
- Jeśli `fit-log-table-width` jest wdrożona wcześniej, ta zmiana tylko uogólnia jej funkcję do wycinka.
- Jeśli później, ta zmiana wprowadza `fit_widths`, a tamta z niej korzysta.

Alternatywa: osobna funkcja w `cluster_view.rs`. Odrzucona, bo ta sama logika w dwóch miejscach rozjedzie się przy pierwszej poprawce.

### D2. Kolumna Serwer: źródła w spocie

`Spot` dostaje pole `sources: Vec<u32>`, czyli numery serwerów w kolejności nadejścia.
- `parse_line` zostawia je puste.
- `on_cluster` ustawia `vec![id]` przed `SpotList::add`.
- `SpotList::add` przy powtórzeniu dopisuje brakujące źródło do istniejącego spotu i zwraca `true`, bo wiersz się zmienił.

Widok zamienia numery na bieżące nazwy z `ClusterSettings`. Numer usuniętego serwera jest pomijany. Kolumna Serwer jest ostatnia, 110 px.

Alternatywy:
- Nazwa serwera zapisana w spocie. Odrzucona, bo po zmianie nazwy w Ustawieniach tabela pokazywałaby starą.
- Tylko pierwszy serwer. Odrzucona, bo przy dwóch serwerach informacja „ten spot jest w obu sieciach” jest przydatna i nic nie kosztuje.

Pole w `hlog-core` to zwykły `u32`; rdzeń nie zna ustawień serwerów.

### D3. Historia konsoli dla każdego serwera

`App.console: BTreeMap<u32, Console>`. Linie z serwera, wysłane polecenia (`> sh/dx 5`) i komunikat o łączeniu trafiają do historii jego numeru, bez prefiksu `[nazwa]`. Pokazywana historia to historia `console_target`.

Lista wyboru przy polu poleceń zawiera serwery połączone oraz serwery, które mają historię.
- Przycisk Wyślij i Enter działają tylko dla serwera połączonego (`cmd` gotowy).
- Rozłączenie nie usuwa historii ani nie zmienia wyboru, żeby można było doczytać, co serwer odpowiedział przed rozłączeniem.
- Usunięcie serwera w Ustawieniach (`ClusterRemove`) usuwa jego historię. Jeśli to był wybrany serwer, wybór przechodzi na pierwszy z pozostałych.
- Gdy nic nie jest wybrane, połączenie z serwerem wybiera go, tak jak dziś.

Alternatywa: jedna konsola z filtrem po serwerze. Odrzucona, bo i tak trzeba przechowywać numer serwera przy każdej linii, a limit 500 linii byłby wspólny i szybki serwer wypychałby historię wolnego.

## Risks / Trade-offs

- [Spot powtórzony po 30 s przez drugi serwer zmienia wiersz, który użytkownik właśnie ogląda] → Zmienia się tylko kolumna Serwer; wiersz nie przesuwa się, bo miejsce wynika z czasu spotu.
- [Kilka serwerów po 500 linii] → Kilka serwerów to kilkaset kilobajtów; bez znaczenia.
- [`add-dx-cluster` jeszcze niezarchiwizowana] → Archiwizacja tej zmiany dopiero po niej; zadanie 3.5 `add-dx-cluster` nie zależy od tej zmiany.

## Migration Plan

Bez migracji danych. Historia konsoli i spoty są tylko w pamięci, a ustawienia się nie zmieniają.
