# Projekt: problematyczne wpisy z importu jako ADIF

## Context

- Import ADIF: `ImportSummary` ma numery rekordów w `rejected` i `duplicates`, a same rekordy są w `Arc<Adif>` w aplikacji. Etap `ImportStage::Running` tego `Arc` nie trzyma, więc po imporcie rekordy znikają.
- Potwierdzenia: `qsl::ImportReport::unmatched` to gotowe teksty. Plik czyta rdzeń, więc aplikacja nie ma rekordów. Import z pliku i pobranie z LoTW i eQSL dają ten sam raport.
- Synchronizacja: `sync::plan` ma obie migawki, ale `DoubleLogged` i `Mismatch` niosą tylko opis. `QsoRecord` ze slave ma nadpisania, a `adif::export_record` potrzebuje `Qso` z wartościami efektywnymi stacji.
- Raporty to `Vec<String>`: import ADIF pokazuje je w swoim oknie, pozostałe przez `OpenLog::show_report`.
- ADIF nie ma składni komentarzy. Czytniki pomijają tekst poza znacznikami, tak samo `adif::parse`. Znak `<` w takim tekście zaczyna znacznik.

## Goals / Non-Goals

**Goals:**

- Jeden typ wpisu i jedno okno dla trzech rodzajów importu.
- Tekst, który `adif::parse` odczytuje z powrotem bez strat.

**Non-Goals:**

- Zachowanie bajtów pliku źródłowego: zapis znaczników jest kanoniczny (wielkie litery, bez typów pól, UTF-8), a wartości te same.
- Uogólnienie raportów wysyłki do serwisów.

## Decisions

### D1. Wspólny wpis: komentarz i rekord

`adif::Problem { comment: String, record: Vec<Field> }` i funkcja `adif::write_problems(header, problems) -> String` w rdzeniu. Nagłówek to opis, pola z `header_fields` i `<EOH>`. Każdy wpis to linia komentarza, linia rekordu z `write_record` i pusta linia.

Funkcja sama czyści komentarz: `<` zamienia na `(`, `>` na `)`, a znaki nowej linii na spacje. Dane rekordu trafiają do komentarza (znak, wartości różnic), więc czyszczenie w jednym miejscu jest pewniejsze niż w każdym tłumaczeniu. Wartości pól zostają bez zmian, bo chroni je długość w znaczniku.

Alternatywa: komentarz w polu `APP_OXILOG_…` albo `COMMENT`. Trafiłby do logu przy ponownym imporcie.

### D2. Komentarze tworzy aplikacja, rekordy podaje rdzeń

Tłumaczenia są w `crates/app`, więc rdzeń zwraca dane, a aplikacja składa `Vec<Problem>`:

- **Import ADIF:** `ImportStage::Running` dostaje `Arc<Adif>`; rekord wynika z numeru. `ImportSummary` się nie zmienia. Teksty `adif-report-rejected-line` i `adif-report-duplicate-*` stają się komentarzami.
- **Potwierdzenia:** `unmatched: Vec<Unmatched { record: usize, description: String, fields: Vec<Field> }>`.
- **Synchronizacja:** `DoubleLogged` i `Mismatch` dostają `record: Vec<Field>` ze slave. Komentarz używa istniejących `sync-report-double-item` i `difference`.

Raport synchronizacji powstaje na masterze i nie jest przesyłany, więc wersja danych sieciowych się nie zmienia.

### D3. Rekord QSO ze slave przez kod eksportu

Funkcja w `sync.rs` składa `Qso` z `QsoRecord` i `effective_station`, a potem woła `export_record` z nazwą profilu i `adif_extra`. Rozkład `QsoRecord` i `NewQso` bez `..` wymusi decyzję przy nowym polu, tak jak w `contact_fields`. Rekord powstaje tylko dla QSO, które trafiają do raportu.

Test porównuje wynik z `export_adif` tego samego QSO ze slave.

### D4. Raport z wpisami

`OpenLog::report` staje się strukturą `Report { title, lines, problems: Arc<Vec<Problem>> }`, a `ImportStage::Done` niesie `lines` i `problems`. Raporty bez wpisów (wysyłka, przeliczenie DXCC) podają pustą listę i nie mają przycisku.

Kolejność wpisów: odrzucone przed duplikatami, niezgodne przed podwójnie zalogowanymi. Limit pokazywania nie ukryje więc ważniejszych.

### D5. Okno jako warstwa okna głównego

Stan `OpenLog::problems_view: Option<ProblemsView>` ma własny `Arc` wpisów, `text_editor::Content` i błąd ostatniego kopiowania albo zapisu. Raport z pobrania w tle, który zastąpi podsumowanie, nie zmieni więc otwartego okna.

Okno jest warstwą `modal` nad raportem i oknem importu, jak pozostałe okna dialogowe. Esc zamyka najpierw je. Zamknięcie logu usuwa stan.

Alternatywa: osobne okno systemowe. Wymagałoby nowego `WindowKind` i położenia w ustawieniach, a okno żyje tylko razem z podsumowaniem.

### D6. Pole tylko do odczytu

`text_editor` z czcionką o stałej szerokości. `on_action` wykonuje wszystkie akcje poza `Action::Edit`, więc działają zaznaczanie, przewijanie i kopiowanie zaznaczenia. Bez `on_action` pole byłoby nieaktywne i nie dałoby się w nim zaznaczać.

Tekst trafia do pola dopiero po pierwszym układzie okna (`Action::Fill`): pole bez rozmiaru układa cały tekst, co przy 500 wpisach po 1 kB trwa ok. 2,4 s, a z rozmiarem tylko widoczny fragment (ok. 15 ms).

Pole dostaje pierwsze 500 wpisów, tyle ile dziś raport ADIF; pod nim jest „… i N więcej”. Stała jest jedna dla wszystkich importów.

### D7. Kopiowanie i zapis całości

Oba przyciski budują tekst ze wszystkich wpisów dopiero po naciśnięciu, w `spawn_blocking`, bo przy dużym logu ma on dziesiątki MB. Gotowy tekst trafia do schowka albo do pliku. Domyślna nazwa to `default_file_name` z przyrostkiem `-problems`.

Wynik idzie przez `Core::info` albo `Core::error`, więc jest na pasku stanu i w Dzienniku w tej samej, przetłumaczonej postaci. Okno pokazuje u siebie tylko błąd; komunikat o udanym kopiowaniu albo zapisie jest tam zbędny.

## Risks / Trade-offs

- [500 wpisów z długimi rekordami spowolni pole tekstowe] → zadanie 2.3 mierzy otwarcie i przewijanie; gdy wynik będzie zły, zmniejszyć stałą razem z liczbą w specyfikacji.
- [Inny program źle odczyta tekst między rekordami] → specyfikacja ADIF każe go pomijać; plik jest przede wszystkim do poprawienia i ponownego importu w OxiLog.
- [Ponowny import niezgodnego QSO z synchronizacji zwykle da duplikat] → README kieruje do Edycji QSO.
- [Pamięć: rekordy żyją do zamknięcia podsumowania] → plik ADIF i tak był w pamięci w czasie importu, a zamknięcie zwalnia wszystko.
