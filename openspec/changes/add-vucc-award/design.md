# Projekt techniczny VUCC

## Context

`Award` rozróżnia dziś dyplomy zamknięte i referencyjne. `WorkedRow` grupuje QSO przed zastosowaniem reguł dyplomu. Brakuje w nim lokatorów, źródła potwierdzenia, własnego QTH i propagacji dla pojedynczej łączności.

Import raportu LoTW dopasowuje rekord do QSO w `qsl::plan`, a `set_confirmations` zapisuje status i datę w transakcji. Dane dodatkowe ADIF z importu logu są zachowywane w `adif_extra`.

Tabela pasm w `band.rs` kończy się na 70CM. Połączenie SQLite ma włączone klucze obce (`db.rs`).

Zmiana jest pierwszą częścią VUCC. Druga (`add-vucc-card-qth-scope`) dodaje lokatory z karty, edycję danych kwalifikacji w Edycji QSO oraz wybór i poświadczenie zakresu QTH. Tabela z tej zmiany ma już miejsce na dane karty i znacznik ponownej weryfikacji, więc druga zmiana nie musi zmieniać schematu.

## Goals / Non-Goals

**Goals**

- Każdy naliczony lokator da się powiązać z kwalifikującym się QSO i jego źródłem.
- Kwalifikacja VUCC nie wymaga zmiany sposobu agregacji pozostałych dyplomów.
- Uzupełnienie danych w istniejącym logu działa także dla już dopasowanych potwierdzeń LoTW.

**Non-Goals**

- Lokatory z karty, edycja danych kwalifikacji i zakres QTH: zmiana `add-vucc-card-qth-scope`.
- Geokodowanie znaków lub adresów i automatyczne zatwierdzanie zakresów QTH.
- Synchronizacja przyznanych kredytów oraz przesyłanie danych do ARRL.

## Decisions

### Pasma mikrofalowe

Tabela pasm w `band.rs` dostaje pasma ADIF 33CM, 23CM, 13CM, 9CM, 6CM, 3CM, 1.25CM, 6MM, 4MM, 2.5MM, 2MM, 1MM i SUBMM, z granicami ze specyfikacji ADIF. Rozpoznawanie pasma z częstotliwości działa wtedy w całym programie także na mikrofalach, a kolejność kolumn innych dyplomów się nie zmienia.

### Dane wejściowe z QSO

Dodać osobny odczyt lekkich rekordów VUCC po stronie rdzenia. Ma zwracać:
- identyfikator, czas, pasmo i częstotliwość;
- lokator korespondenta, efektywny lokator własny i profil;
- flagi potwierdzeń LoTW i karty;
- lokatory z tabeli potwierdzeń;
- kolumny VUCC opisane niżej.

Dane pobierać jednym zapytaniem z `LEFT JOIN` na tabelę potwierdzeń, bez zapytania dla każdego QSO. Odczyt obejmuje także wiersze z brakującymi polami, potrzebne do licznika QSO wymagających uzupełnienia.

### Kolumny VUCC w `qso`

Pola potrzebne do liczenia nie siedzą w `adif_extra`, tylko w kolumnach `qso` nazwanych jak pola ADIF:
- `vucc_grids` i `my_vucc_grids` (TEXT): lista dwóch albo czterech lokatorów, zapisana wielkimi literami, rozdzielona przecinkami;
- `prop_mode` (TEXT): wartość z enumu ADIF `PROP_MODE`;
- `band_rx` (TEXT): pasmo z tabeli pasm;
- `freq_rx` (INTEGER): częstotliwość odbioru w Hz, w tej samej jednostce co `freq_hz`;
- `app_oxilog_airborne` i `app_oxilog_laser` (INTEGER 0/1, NULL = brak pola).

Bez nowej migracji: kolumny trafiają do tabeli `qso` w `0001_init.sql` i do widoku `qso_effective` w `0008_adif_extra.sql`. `my_vucc_grids` jest polem QSO bez odpowiednika w Profilu QSO; dziedziczenie z profilu może dodać późniejsza zmiana.

Import ADIF zapisuje poprawne wartości w kolumnach. Wartość niepoprawna (lista niesąsiadujących pól, nieznany `PROP_MODE`, pasmo spoza tabeli, `APP_OXILOG_*` inne niż Y albo N) zostaje w `adif_extra` jako pole dodatkowe, tak jak niepoprawne wartości innych pól. Eksport zapisuje pola z kolumn. `adif_extra` zostaje tylko na pola, których program nie obsługuje.

Alternatywa: czytać te pola parserem ADIF z `adif_extra`. Odrzucona, bo pola, z których program liczy i które edytuje (`add-vucc-card-qth-scope`), mają być zwykłymi polami QSO, a pola dodatkowe z założenia nie są edytowalne.

ADIF nie ma pola dla łączności ze stacją w powietrzu ani jednoznacznego oznaczenia łączności laserowej. Używać własnych pól aplikacji:
- `APP_OXILOG_AIRBORNE` z wartością `Y`: stacja korespondenta w powietrzu, QSO pominięte;
- `APP_OXILOG_LASER` z wartością `Y`: QSO na SUBMM liczy się w kategorii Laser.

QSO na SUBMM bez `APP_OXILOG_LASER` nie dostaje kredytu i liczy się w QSO wymagających sprawdzenia. Pracę przez aktywny przemiennik oznacza standardowe `PROP_MODE=RPT`. W tej zmianie te kolumny wypełnia import ADIF, a ich edycję doda `add-vucc-card-qth-scope`.

Rozszerzenie `WorkedRow` o wszystkie te pola rozbiłoby agregaty używane przy pozostałych dyplomach.

### Tabela lokatorów potwierdzeń w schemacie

Bez nowej migracji: tabela trafia wprost do istniejącego schematu w `0001_init.sql`, a wersja schematu zostaje 8. Do wydania pierwszej wersji programu schemat zmienia się w miejscu, a migracje pojawią się dopiero po wydaniu.

```sql
CREATE TABLE qso_grid_confirmation (
    qso_id       TEXT NOT NULL REFERENCES qso (id) ON DELETE CASCADE,
    source       TEXT NOT NULL CHECK (source IN ('LOTW', 'CARD')),
    gridsquare   TEXT,
    vucc_grids   TEXT,
    needs_review INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (qso_id, source)
);
```

- Jeden wiersz na źródło potwierdzenia. `gridsquare` przechowuje pojedynczy lokator, a `vucc_grids` listę graniczną. Nazwy kolumn pochodzą od pól ADIF.
- Usunięcie QSO usuwa jego wiersze przez klucz obcy.
- Tabela w nowym logu zaczyna pusta, więc nie ma żadnych kredytów, dopóki import LoTW jej nie wypełni.
- Wiersze `CARD` i `needs_review` zapisuje dopiero `add-vucc-card-qth-scope`. W tej zmianie odczyt je uwzględnia, ale nic ich nie tworzy.
- Lokatory z logu pozostają osobnym wejściem.

### Import LoTW z lokatorami

Rozszerzyć wynik `qsl::plan` o lokatory z poprawnego rekordu LoTW, także dla dopasowanego, wcześniej potwierdzonego QSO. Zachować zasady dopasowania, klasyfikację raportu i wcześniejszą datę otrzymania przy samym uzupełnieniu lokatora.

Zapis statusu i lokatorów odbywa się w jednej transakcji `set_confirmations`. Poprawny ponowny raport LoTW zastępuje lokatory tego źródła. Pusty lub błędny lokator ich nie kasuje.

Przy liczeniu VUCC sama flaga LoTW albo karty bez lokatora ze źródła kwalifikuje QSO do uzupełnienia. Uzupełnienie przez domyślne kopiowanie `Qso.grid` przypisałoby potwierdzeniu dane niewynikające ze źródła.

### Lokatory i kwalifikacja

**Lokatory:**
- Walidować format Maidenhead przed skróceniem do czterech znaków.
- Lista graniczna musi opisywać dwa pola ze wspólną krawędzią albo cztery ze wspólnym narożnikiem.
- Gdy rekord zawiera listę i pojedynczy lokator, sprawdzić, czy skrócony lokator należy do listy.
- Pracę równocześnie z tych pól poświadcza źródło. Geometria listy służy wyłącznie do wykrywania błędnych danych.
- Przy sprzeczności między potwierdzeniami zgłosić QSO do weryfikacji i wstrzymać jego CFD.

**Propagacja i pasmo:**
- `PROP_MODE=SAT` klasyfikować przed analizą pasm.
- Dla innych QSO porównać pasma nadawania i odbioru, jeśli są podane.
- Brak `BAND_RX` w zwykłym QSO oznacza to samo pasmo, chyba że jest sprzeczna częstotliwość odbioru.
- Starsze QSO bez informacji o propagacji liczyć jako zwykłe QSO na swoim paśmie. Wynik i tak jest wstępny.

Niejednoznaczne pasmo, konflikt lokatorów ani wykluczony typ łączności nie mogą same nadać kredytu.

### Wynik wstępny i własne QTH

Bez zweryfikowanego zakresu wynik obejmuje wszystkie QSO i jest oznaczony jako wstępny. QSO bez efektywnego lokatora własnego liczy się w QSO wymagających uzupełnienia, ale jego lokator korespondenta nadal wchodzi do wstępnego WKD.

Grupowanie według QTH, wybór zakresu i poświadczenie limitu odległości doda `add-vucc-card-qth-scope`. Odczyt z tej zmiany zwraca już profil i efektywny lokator własny, żeby tamta zmiana nie wymagała zmian w rdzeniu.

### Stan i odświeżanie

Dodać wariant VUCC w `Award` i osobny stan odczytywany w tle przy pierwszym otwarciu okna Dyplomy. Wpis VUCC na liście pokazuje wtedy liczbę, a wynik jest gotowy do ponownego użycia.

Stan unieważniać przy:
- otwarciu innego logu;
- zapisie, edycji i usunięciu QSO;
- imporcie logu i potwierdzeń;
- zmianie profilu albo pól stacji.

Otwarte okno Dyplomy odświeżać od razu po unieważnieniu. Jeżeli wynik odczytu wróci dla starej wersji danych albo innego logu, pominąć go. Liczyć zbiory poza pętlą renderowania.

Deduplikować po kategorii i czteroznakowym lokatorze. Liczbę QSO wymagających sprawdzenia podawać raz na QSO, nawet przy kilku brakach.

## Risks / Trade-offs

- [Starsze logi nie zawierają szczegółów LoTW i propagacji] → Zachować dane historyczne i udostępnić wstępne wyniki z informacją, które QSO wymagają sprawdzenia.
- [Wynik obejmuje QSO z różnych QTH] → Oznaczenie wyniku jako wstępnego. Rozdzielenie według QTH przyjdzie w `add-vucc-card-qth-scope`.
- [Dwa źródła pokazują sprzeczne lokatory] → Pokazać konflikt zamiast zaliczać sumę obu wersji.
- [Własne pola `APP_OXILOG_*` nie są rozumiane przez inne programy] → Zostają w eksporcie ADIF jako pola aplikacji, które inne programy pomijają.

## Migration Plan

Nie dotyczy: przed wydaniem pierwszej wersji nie ma zgodności wstecz ani migracji. Istniejące logi deweloperskie w wersji 8 nie dostaną nowej tabeli i trzeba je utworzyć od nowa, na przykład przez nowy log i ponowny import pliku ADIF. Lokatory LoTW uzupełnia potem import raportu LoTW.
