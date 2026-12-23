# Projekt: okno łączności dyplomu

## Context

- Okna Log i Last QSO dzielą tabelę (`table.rs`), listę wierszy `OpenLog::rows` i wybór kolumn według `QsoTable`. Widok okna Log to wektor indeksów z `listview::view(rows, filter, sort)`.
- Komunikaty filtrów i sortowania (`Search`, `FilterBand`, …, `SortBy`) działają dziś tylko na oknie Log. Filtr okna Log w trybie Contest jest zablokowany na profilu zawodów.
- Dyplomy liczą podmiot z `WorkedRow` (`ClosedAward::key`, `RefAward::field`), a VUCC z `vucc::category` i `vucc::squares`. `QsoRow` ma wszystkie potrzebne pola, więc nowe okno nie potrzebuje zapytania do bazy.
- Dyplomy wyznaczają pasmo z częstotliwości, gdy pole pasma jest puste. Filtr okna Log porównuje tylko zapisane pasmo.
- `WindowKind::own_window` daje osobne okno systemowe w obu trybach i zachowanie przy zmianie trybu pracy (tak działają Dyplomy).
- Dwuklik na mapie VUCC wraca dziś do całego widoku.

## Goals / Non-Goals

**Goals:**

- Liczba QSO w oknie zgadza się z liczeniem dyplomu, bo oba miejsca używają tych samych funkcji.
- Wspólny pasek filtrów i tabela dla okna Log i nowego okna.

**Non-Goals:**

- Zmiana liczenia dyplomów i filtr podmiotu w oknie Log.

## Decisions

### D1. Podmiot jako pole filtra

`listview::Filter` dostaje pole `subject: Option<Subject>`:

- `Closed(ClosedAward, Key)`,
- `Ref(RefAward, String)`,
- `Vucc { square, satellite }`.

`Filter::matches` łączy podmiot z pozostałymi warunkami. Filtr okna Log ma zawsze `None`. Dzięki temu czyszczenie filtrów, licznik i odświeżanie działają bez osobnej ścieżki.

Alternatywa: gotowa lista identyfikatorów QSO z okna Dyplomy. Nie odświeżałaby się po edycji QSO i nie dałaby zmienić pasma.

### D2. Jedna reguła dla dyplomu i listy

Reguły podmiotu przechodzą do funkcji, które przyjmują same pola:

- `ClosedAward::key` dostaje kraj, strefę, kontynent i stan zamiast całego `WorkedRow`,
- podział i ujednolicenie referencji z `RefList::add` staje się osobną funkcją,
- VUCC używa `vucc::category` i `vucc::squares`.

Test porównuje dla każdego dyplomu, podmiotu i pasma, czy lista jest niepusta dokładnie wtedy, gdy dyplom pokazuje podmiot jako zrobiony.

### D3. Pasmo obowiązujące w filtrze

Filtr pasma i lista pasm do wyboru używają pasma wielkimi literami, a gdy go brak, pasma z częstotliwości (`band_for_freq`). Reguła jest wspólna, więc okno Log też znajdzie QSO bez zapisanego pasma. Bez tego dwuklik na literach mógłby pokazać pustą listę.

### D4. Kategoria VUCC jako filtr pasma

Kategoria pasma ustawia `satellite: false` i zwykły filtr pasma. Operator może więc zmienić pasmo i zobaczyć ten sam lokator gdzie indziej. Satellite ustawia `satellite: true` bez pasma. Warunek podmiotu wymaga, żeby `category` zwróciła odpowiednio kategorię pasma albo Satellite, więc QSO nieliczone w VUCC (przemienniki, różne pasma nadawania i odbioru) nie wchodzą na listę.

### D5. Stan okna

`OpenLog` dostaje strukturę `QsoList { filter, sort, view }` dla nowego okna. Pola okna Log zostają bez zmian. Widok nowego okna jest liczony w `refresh_views` tylko wtedy, gdy okno jest otwarte. Stan znika razem z `OpenLog`, więc nowy log zaczyna bez podmiotu.

Wybór podmiotu zastępuje cały `Filter`, przewija listę na początek, a sortowanie zostawia.

### D6. Komunikaty z tabelą

Komunikaty filtrów, czyszczenia i sortowania dostają parametr `QsoTable`. Blokada profilu w trybie Contest dotyczy tylko `QsoTable::Log`. Pasek filtrów `log_filters` też dostaje `QsoTable` i dla nowego okna dodaje na początku podmiot z przyciskiem usunięcia.

Alternatywa: osobny zestaw komunikatów. Powielałby osiem komunikatów i ich obsługę.

### D7. Trzecia tabela

`QsoTable::Award` i `TableId::Award` obsługują kolumny, szerokości, menu i przewijanie. `QsoColumns` dostaje pola `award` i `award_widths`; brak pól w pliku daje kolumny domyślne okna Log. Kolumny wymiany są dodawane w trybie Contest tylko dla Log i Last QSO. Ukrycie kolumny sortowania przywraca sortowanie domyślne w tym oknie, w którym ją ukryto.

### D8. Okno

Nowe `WindowKind::AwardContacts` jest `own_window` i `needs_log`, spoza `MENU`. Domyślny rozmiar jest taki jak okna Log. Zapis układu pomija je na liście otwartych okien, a prostokąt zapisuje jak dla Dyplomów. Zamknięcie i otwarcie logu zamyka okno.

### D9. Kliknięcia w tabelach

- Opis podmiotu (wszystkie kolumny przed pasmami) to jeden `mouse_area` z `on_press`.
- Komórka z literami to `mouse_area` z `on_double_click`.
- Reagują tylko podmioty zrobione w dowolnej grupie i komórki z literami.

Pojedyncze kliknięcie na opisie i dwuklik na literach są takie, jak opisał je użytkownik. Dwuklik na opisie też działa, bo drugie kliknięcie ustawia ten sam filtr.

`ClosedRow` dostaje klucz podmiotu, bo dziś ma tylko teksty.

### D10. Dwuklik na mapie VUCC

Dwuklik sprawdza pole pod kursorem (`square_at`). Gdy pole jest zrobione w wybranej kategorii, mapa publikuje wybór lokatora i nie zmienia widoku. W pozostałych miejscach wraca do całości jak dotąd. Na mapie całego świata pola są powiększone do 5 px, więc trafienie liczy się po powiększonym prostokącie (`mark_rect`), a przy kilku trafieniach wygrywa pole, którego środek jest najbliżej.

### D11. Edycja QSO z osobnego okna

W trybie jednookienkowym Edycja QSO jest warstwą okna głównego. `open_edit` przenosi wtedy na wierzch okno główne; dziś `raise` nic nie robi, gdy okno nie ma własnego okna systemowego.

### D12. Dziennik

Otwarcie okna i filtrowanie nie mają wpisów, tak jak w oknie Log. Nowe są tylko ostrzeżenia o błędnych kolumnach z nazwą okna „Award contacts”.

## Risks / Trade-offs

- [Zmiana komunikatów filtrów dotyka okna Log i trybu Contest] → istniejące testy filtrów, blokady profilu i powrotu z zawodów muszą przejść bez zmiany oczekiwań.
- [Trzeci widok przy 100 000 QSO wydłuża każde odświeżenie] → liczony tylko przy otwartym oknie; czas mierzony w zadaniu 4.1.
- [Dwuklik na lokatorze zajmującym dużą część mapy nie wraca do całości] → największe powiększenie to 60° × 30°, więc obok zawsze jest miejsce poza lokatorem; można też oddalić kółkiem.
- [Zmiana `add-vucc-qth-scope` doda zakres własnych QTH] → wtedy lista może pokazać więcej QSO niż poświadczony wynik; ta zmiana musi zdecydować, czy zakres ma zawężać listę.
