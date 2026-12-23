# Design

## Context

- `table.rs` rysuje obie tabele jedną funkcją `table_in(app, which, size)`. Nagłówki (`columns()`), szerokości (`WIDTHS`) i komórki (`vec![…]` w pętli) to trzy równoległe listy połączone tylko kolejnością. W trybie Contest dochodzą cztery kolumny z `CONTEST_WIDTHS`.
- `SortColumn` w `listview.rs` wymienia dziś 18 kolumn: 14 zwykłych i 4 z zawodów.
- Lista QSO jest w całości w pamięci jako `QsoRow`, lekki wiersz z częścią pól. Nadpisania ma tylko dla trzech pól stacji. Widok `qso_effective` ma już wszystkie potrzebne kolumny.
- `fit_widths` ma rozmiar tablicy znany przy kompilacji (`[f32; N]`) i jest wspólna z tabelą spotów.
- Nieznany wariant enuma w RON unieważnia cały plik ustawień, dlatego `modes` jest zbiorem tekstów.
- Last QSO przy pustym znaku rysuje samą podpowiedź zamiast tabeli.
- Menu Band Mapy (`with_menu`, `bandmap_menu`) i lista paska menu (`menu_dropdown`) są wzorcami warstwy nad zawartością z zamykaniem kliknięciem obok.

## Goals / Non-Goals

**Goals:**
- Jedna definicja kolumny: nagłówek, szerokość, komórka i sortowanie wynikają z tej samej wartości.
- Uszkodzony wpis kolumn nie psuje reszty ustawień.
- Sortowanie i wyszukiwanie w logu ze 100 000 QSO nadal poniżej 0,5 s.

**Non-Goals:**
- Ogólny mechanizm kolumn dla tabel spotów, dyplomów i DXCC.

## Decisions

### D1. Kolumna jako jedna wartość

`SortColumn` zmienia nazwę na `Column`. `Column::ALL` ma 58 kolumn w kolejności menu i tabeli, podzielonych na grupy z wymagania „Dostępne kolumny”. Pola stacji to jeden wariant z indeksem w `STATION_FIELDS`, w kolejności tej listy, więc nowe pole stacji samo trafia do menu. Grupa wymiany jest ostatnia, dzięki czemu układ w trybie Contest zostaje jak dziś.

`table.rs` ma dla kolumny funkcje z pełnym `match`: nagłówek, szerokość podstawową i komórkę. `table_in` składa listę widocznych kolumn raz i używa jej wszędzie. `fit_widths` przyjmuje wycinek i zwraca `Vec<f32>`; algorytm bez zmian.

Etykieta w menu jest pełna, np. „Lokator korespondenta” i „QTH stacji”, a nagłówek tabeli może być krótszy, ale też jednoznaczny. Pola stacji dostają osobne klucze tłumaczeń dla tabeli, bo `field-my_city` („QTH”) i podobne są zrozumiałe tylko w edytorze profilu.

### D2. Pełny wiersz listy

`QsoRow` dostaje brakujące pola łączności, korespondenta, potwierdzeń i wysyłki, z tych samych typów co `Qso`. Zapytanie `row_select` i `read_row` czytają je z `qso_effective`; odczyt używa wspólnych funkcji z `read_qso`.

Pola stacji są w `Arc<StationValues>`. Przy wczytywaniu listy QSO bez nadpisań z tego samego profilu dzielą jeden obiekt, więc 16 pól nie jest powielanych w każdym wierszu. Maska nadpisań ma jeden bit na pozycję w `STATION_FIELDS` (`u16`), z testem, że lista się w niej mieści. Obecni użytkownicy pól `station_call`, `my_grid` i `contest_id` przechodzą na odczyt z tego obiektu.

Zmiana profilu już dziś wczytuje listę od nowa, więc nowe wartości pojawią się bez dodatkowej obsługi. Trzeba sprawdzić, że wiersze odświeża także zapis potwierdzeń i stanów wysłania.

Alternatywy:
- Czytać z bazy tylko wybrane kolumny: mniej pamięci, ale zaznaczenie kolumny wymaga ponownego wczytania całego logu, a wiersz ma pola puste z dwóch różnych powodów.
- Dociągać pełne QSO dla widocznych wierszy: nie da się wtedy sortować według dodanych kolumn.

### D3. Zapis w ustawieniach

`Settings` dostaje pole `columns: QsoColumns { log, last_qso }`, w obu polach `BTreeSet<String>`. Nazwa kolumny w pliku to nazwa z widoku `qso_effective` (np. `qso_time`, `call`, `my_city`). Potwierdzenia i wysłania używają nazwy kolumny z datą (np. `lotw_qslrdate`, `lotw_qslsdate`), tak jak dzisiejsze klucze `field-…`, a nazwa profilu to `profile_name`. `#[serde(default)]` na obu poziomach daje domyślny zestaw właściwy dla okna. Wersja formatu ustawień się nie zmienia.

`Settings::upgraded` usuwa nieznane nazwy, zapisując WARN w źródle `settings` („Unknown column {name} for {Log|Last QSO} in the settings file; ignored”), a pusty zbiór zastępuje domyślnym. Tak samo działa kontrola `band_limits`.

Metody odczytu widocznych kolumn, zmiany jednej kolumny i przywrócenia domyślnych są jedynym dostępem z reszty programu. Zmiana nie usuwa ostatniej kolumny, więc reguła działa także poza widokiem. Kolumny wymiany w trybie Contest dokłada odczyt, a zapisany wybór się nie zmienia.

### D4. Menu na nagłówku

`mouse_area` w iced nie podaje położenia kliknięcia. Nagłówek dostaje mały własny widżet opakowujący, jak ten w `run_keys.rs`: przy prawym przycisku nad nagłówkiem wysyła komunikat z oknem tabeli i położeniem kursora w oknie systemowym. Lewy przycisk przechodzi do nagłówka i sortuje jak dotąd.

Menu jest rysowane na poziomie okna systemowego, nie ramki: w trybie jednookienkowym nad ramkami i pod oknami dialogowymi, w wielookienkowym nad zawartością okna Log albo Last QSO. Ramka Last QSO bywa niższa niż kilka pozycji, a menu ma ich 58. Menu ma `style::menu`, nagłówki grup, pola wyboru (`checkbox` ze `style::check`), na końcu linię i „Przywróć domyślne”. Jest przesuwane tak, żeby mieściło się w oknie, a dłuższe niż okno przewija się. Warstwa menu istnieje także, gdy jest puste, żeby otwarcie nie kasowało fokusu i przewinięcia pod spodem (jak w `modal`).

Menu pozostaje otwarte po zmianie zaznaczenia, bo zwykle wybiera się kilka kolumn naraz.

Alternatywy: przycisk „Kolumny” (zabiera miejsce w niskiej ramce) i podmenu dla grup (więcej kodu, a przewijana lista wystarcza).

### D5. Nagłówek Last QSO

Last QSO zawsze rysuje tabelę. Przy pustym znaku lista wierszy jest pusta, a pod nagłówkiem stoi dotychczasowa podpowiedź „Wpisz znak…”. Bez QSO ze stacją pod nagłówkiem nie ma nic.

### D6. Stan menu i Esc

`App` ma pole ze stanem otwartego menu (okno tabeli i położenie), niezapisywane. Otwarte jest najwyżej jedno menu kolumn. Zamykają je: kliknięcie poza nim, Esc, zamknięcie okna z tabelą, przełączenie trybu okien i zamknięcie logu.

Obsługa Esc stoi obok obsługi menu Band Mapy, przed przerwaniem CW i czyszczeniem New QSO, i dotyczy tylko okna systemowego z menu. Okna dialogowe mają pierwszeństwo jak dotąd.

### D7. Sortowanie

Gdy po zmianie w Log ukryta jest kolumna z `log.sort`, sortowanie wraca do `Sort::default()` i widok jest przeliczany. To samo dotyczy `previous_sort`, czyli sortowania czekającego na wyjście z trybu Contest, oraz przywrócenia domyślnych kolumn. O ukryciu dla `log.sort` decydują kolumny faktycznie widoczne, a dla `previous_sort` zapisany wybór.

Domyślne sortowanie według czasu działa także przy ukrytej kolumnie czasu; nagłówek nie pokazuje wtedy kierunku.

### D8. Dziennik

Zmiana kolumn dotyczy tylko wyglądu, więc nie ma wpisu. Wpis WARN dostaje tylko nieznana nazwa w pliku ustawień (D3).

## Risks / Trade-offs

- [Większy wiersz: przy 100 000 QSO szacunkowo kilkadziesiąt MB więcej i dłuższe wczytywanie] → Wspólne pola stacji (D2) i pomiar na logu z `crates/core/examples/generate.rs` przed zakończeniem zmiany.
- [Menu na prawym przycisku jest trudne do odkrycia] → Podpowiedź nagłówka w Log i opis w README.
- [Wszystkie 58 kolumn daje bardzo szeroką tabelę] → Tabela przewija się w poziomie jak dotąd, a komórki powstają tylko dla widocznych wierszy.
- [Użytkownicy Last QSO stracą z widoku np. RST i lokator] → To zamierzona zmiana domyślna; kolumny można zaznaczyć w menu.
- [Zmiana `fit_widths` dotyka tabeli spotów] → Algorytm zostaje, a istniejące testy szerokości obejmują oba przypadki.
