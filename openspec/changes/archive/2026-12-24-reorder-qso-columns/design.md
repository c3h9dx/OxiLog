# Projekt

## Context

Schemat powstaje z ośmiu plików. `0001_init.sql` tworzy `qso` z polami `my_*` na końcu, ale pliki 0002, 0003, 0004, 0005, 0006 i 0008 dopisują kolejne kolumny przez `ALTER TABLE ADD COLUMN`. SQLite dodaje je zawsze na końcu tabeli. Widok `qso_effective` jest tworzony osiem razy, a liczy się tylko ostatnia wersja.

Program nie zależy od kolejności kolumn: `store.rs` wstawia QSO z listą nazw, a wyniki `SELECT *` czyta po nazwach. Profile zapisuje tak samo.

## Goals / Non-Goals

**Goals:**

- Schemat, który da się przeczytać w jednym miejscu.
- Test, który pilnuje, że `my_*` zostają na końcu, tylko przed `adif_extra`, a widok ma kolejność tabeli.

**Non-Goals:**

- Zmiana kolejności `STATION_FIELDS`, bo to kolejność wyświetlania w programie.
- Porządkowanie listy kolumn w `INSERT` w `store.rs`. Od niej zależy kolejność 70 parametrów, a na bazę nie wpływa.
- Zmiana kolejności kolumn w istniejących logach.

## Decisions

### D1. Kolejność kolumn `qso`

| Grupa | Kolumny |
|---|---|
| Identyfikacja | `id`, `profile_id` |
| Łączność | `call`, `qso_time`, `band`, `freq_hz`, `band_rx`, `freq_rx`, `mode`, `rst_sent`, `rst_rcvd`, `tx_pwr`, `prop_mode`, `sat_name` |
| Zawody | `contest_id`, `stx`, `stx_string`, `srx`, `srx_string` |
| Korespondent | `name`, `qth`, `grid`, `vucc_grids`, `state`, `cnty`, `dxcc`, `cont`, `cqz`, `ituz` |
| Referencje korespondenta | `sota_ref`, `pota_ref`, `wwff_ref`, `iota` |
| Notatka | `comment` |
| Pogoda kosmiczna | `sfi`, `k_index`, `a_index` |
| Karta QSL | `qsl_sent`, `qslsdate`, `qsl_sent_via`, `qsl_via`, `qsl_rcvd`, `qslrdate` |
| LoTW | `lotw_qsl_sent`, `lotw_qslsdate`, `lotw_qsl_rcvd`, `lotw_qslrdate` |
| eQSL | `eqsl_qsl_sent`, `eqsl_qslsdate`, `eqsl_qsl_rcvd`, `eqsl_qslrdate` |
| Club Log | `clublog_qso_upload_status`, `clublog_qso_upload_date` |
| Własna stacja | `operator`, `station_call`, `my_grid`, `my_vucc_grids`, `my_city`, `my_dxcc`, `my_cq_zone`, `my_itu_zone`, `my_state`, `my_cnty`, `my_sota_ref`, `my_pota_ref`, `my_wwff_ref`, `my_iota`, `my_sig`, `my_sig_info` |
| Dodatkowe pola ADIF | `adif_extra` |

- W każdej grupie potwierdzeń najpierw jest wysłanie, potem odbiór.
- `contest_id` jest polem dziedziczonym z profilu, ale opisuje łączność, więc stoi przy numerach zawodów.
- `operator` i `station_call` opisują własną stację, więc stoją tuż przed `my_*`.
- `adif_extra` jest ostatnie, za własną stacją: to długi tekst z pól, których program nie obsługuje.
- Każda grupa ma w SQL krótki komentarz. Typy, `CHECK`, `DEFAULT` i komentarze o znaczeniu kolumn przechodzą bez zmian.

`qso_profile`: `id`, `name`, `locked`, `station_call`, `contest_id`, potem `my_*` w kolejności jak wyżej.

Widok `qso_effective` wymienia te same kolumny w tej samej kolejności co `qso`. `station_call`, `contest_id` i `my_*` nadal są w nim liczone przez `COALESCE` z profilem.

### D2. Jeden plik zamiast ośmiu

Wszystkie kolumny, siedem indeksów i jedna definicja widoku trafiają do `0001_init.sql`. Pliki 0002–0008 usuwamy: po przeniesieniu kolumn zostałyby w nich tylko zbędne kopie widoku. Przeniesienie `contest_id` do profili z pliku 0007 też odpada, bo nowa baza nie ma czego przenosić.

Odrzucone: osobna migracja 9 przebudowująca tabelę. Przed pierwszym wydaniem projekt nie używa migracji, a stary, nieuporządkowany SQL zostałby w repozytorium.

### D3. Wersja schematu zostaje 8

`SQLITE_MIGRATIONS` ma jeden wpis: `version: 8`, `name: "init"`. Zestaw kolumn jest taki sam jak w dzisiejszej wersji 8, więc istniejące logi w tej wersji otwierają się i działają bez zmian. Powrót do 1 sprawiłby, że program odrzuciłby je jako nowsze od znanych. Mechanizm migracji zostaje, bo będzie potrzebny po wydaniu; pierwsza migracja dostanie numer 9.

### D4. Testy

Odpada pięć testów w `migrate.rs`, które zaczynają od wersji 1, 2, 3, 6 i 7, oraz ich funkcja `migrate_to`, bo tych ścieżek już nie ma. Zostają testy pustej bazy, bazy aktualnej, nowszej i obcej. Dziedziczenie z profilu sprawdza `widok_laczy_nadpisania_z_profilem`; trzeba go rozszerzyć o `contest_id`, który sprawdzał usuwany test. Nowe testy w `schema_tests.rs` sprawdzają dokładną kolejność kolumn i listę indeksów.

## Risks / Trade-offs

- [Log w wersji 1–7 nie otworzy się: `CREATE TABLE` trafi na istniejącą tabelę] → transakcja jest wycofywana, więc plik zostaje nietknięty, a program pokazuje błąd bazy. Osobnego komunikatu nie dodajemy, bo to tylko logi deweloperskie.
- [Przy przenoszeniu zginie kolumna, ograniczenie albo indeks] → przed usunięciem plików porównać schemat stary i nowy: nazwy, typy, `NOT NULL` i wartości domyślne z `PRAGMA table_info` bez względu na kolejność, listę indeksów oraz `CHECK`.
- [Inny projekt czyta kolumny po pozycji] → `docs/schema.md` dostaje zdanie, że kolumny należy czytać po nazwach.
