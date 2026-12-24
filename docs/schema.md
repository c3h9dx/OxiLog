# Schemat bazy logu (kontrakt)

Ten dokument opisuje schemat bazy logu w **wersji 4**. Schemat jest kontraktem z innymi projektami korzystającymi z tej samej bazy, na przykład z projektem WWW. Zmiana schematu wymaga nowej migracji i aktualizacji tego dokumentu.

- Migracje SQLite: `crates/core/migrations/sqlite/`
- Migracje PostgreSQL (planowane): `crates/core/migrations/postgres/`, z tą samą numeracją
- Uzasadnienie decyzji: `openspec/changes/archive/2026-12-17-add-log-core/design.md` (D4, D5, D7, D8) i `openspec/changes/add-workspace/design.md` (D7, wersja 2); wersja 4: `openspec/changes/add-dxcc/design.md` (D3)

## Konwencje typów

| Dane | SQLite | PostgreSQL | Uwagi |
|---|---|---|---|
| Identyfikator | `TEXT` | `uuid` | UUID v7 generowany przez aplikację, niezmienny przez cały czas życia rekordu |
| Czas | `TEXT` `YYYY-MM-DDTHH:MM:SSZ` | `timestamptz` | zawsze UTC |
| Częstotliwość | `INTEGER` | `bigint` | w hercach |
| Wartość logiczna | `INTEGER` 0/1 | `boolean` | |
| Znaki, lokatory, referencje | `TEXT` | `text` | wielkimi literami |

## Wersja schematu: `schema_meta`

| Kolumna | Typ (SQLite) | Opis |
|---|---|---|
| `id` | `INTEGER` | zawsze 1 (jeden wiersz) |
| `version` | `INTEGER` | numer wersji schematu |

Zasady migracji:

- Program przy otwarciu logu stosuje brakujące migracje w jednej transakcji.
- Jeśli `version` jest większa niż najnowsza wersja znana programowi, program **odmawia pracy** z logiem i nic w nim nie zmienia. Inne projekty powinny postępować tak samo.
- Baza bez `schema_meta`, która zawiera inne tabele, nie jest logiem i nie jest migrowana.
- Migracje prowadzi wyłącznie ta tabela. Mechanizm migracji nie tworzy innych tabel pomocniczych.

## Historia wersji

| Wersja | Migracja | Zmiany |
|---|---|---|
| 1 | `0001_init.sql` | schemat początkowy |
| 2 | `0002_grid.sql` | kolumna `qso.grid` (lokator korespondenta); widok `qso_effective` odtworzony z tą kolumną |
| 3 | `0003_contacted_refs.sql` | kolumny `qso.sota_ref`, `qso.pota_ref`, `qso.wwff_ref`, `qso.iota` (referencje korespondenta); widok `qso_effective` odtworzony z tymi kolumnami |
| 4 | `0004_dxcc_qsl.sql` | kolumny `qso.dxcc`, `cont`, `cqz`, `ituz` (kraj DXCC korespondenta) i `lotw_qsl_rcvd`, `lotw_qslrdate`, `eqsl_qsl_rcvd`, `eqsl_qslrdate`, `qsl_rcvd`, `qslrdate` (potwierdzenia); indeksy `qso_dxcc_band`, `qso_cqz`; widok `qso_effective` odtworzony |
| 5 | `0005_exchange.sql` | pola wymiany `stx_string` i `srx_string`, indeks `qso_call_band_profile` oraz aktualizacja widoku `qso_effective` |
| 6 | `0006_contest.sql` | numery wymiany `stx` i `srx`, region korespondenta `state`, hrabstwo korespondenta `cnty`, identyfikator zawodów `contest_id` oraz indeks `qso_profile_call` |
| 7 | `0007_profile_contest_id.sql` | `qso_profile.contest_id` oraz dziedziczenie identyfikatora przez QSO. Wspólny identyfikator wszystkich QSO profilu przechodzi do profilu z zachowaniem wartości efektywnych |
| 8 | `0008_adif_extra.sql` | kolumna `qso.adif_extra` (dodatkowe pola ADIF z importu); widok `qso_effective` odtworzony z tą kolumną |

## Metadane logu: `log_meta`

| Kolumna | Typ (SQLite) | Opis |
|---|---|---|
| `id` | `INTEGER` | zawsze 1 (jeden wiersz) |
| `log_id` | `TEXT` | identyfikator logu (UUID v7) |
| `backend` | `TEXT` | `sqlite` albo `postgres`; **tylko do odczytu** (wymusza trigger `log_meta_backend_readonly`) |
| `created_at` | `TEXT` | czas utworzenia logu (UTC) |

## Profil QSO: `qso_profile`

| Kolumna | Typ (SQLite) | Opis |
|---|---|---|
| `id` | `TEXT` | UUID v7 |
| `name` | `TEXT` | nazwa profilu, niepusta |
| `locked` | `INTEGER` | 1 = profil zablokowany: bez edycji pól, przywracania danych i usuwania; logowanie dozwolone |
| pola stacji | (niżej) | `station_call` jest wymagany i niepusty, pozostałe mogą być NULL |

## QSO: `qso`

| Kolumna | Typ (SQLite) | Opis |
|---|---|---|
| `id` | `TEXT` | UUID v7 |
| `profile_id` | `TEXT` | Profil QSO; NULL po usunięciu profilu z zachowaniem QSO. Klucz obcy `ON DELETE RESTRICT` |
| `call` | `TEXT` | znak korespondenta, wymagany |
| `qso_time` | `TEXT` | czas QSO (UTC), wymagany |
| `freq_hz` | `INTEGER` | częstotliwość w Hz |
| `band` | `TEXT` | pasmo (np. `20M`); wymagane jest `freq_hz` albo `band` |
| `mode` | `TEXT` | emisja, wymagana |
| `rst_sent` | `TEXT` | RST nadany |
| `rst_rcvd` | `TEXT` | RST odebrany |
| `stx_string`, `srx_string` | `TEXT` | Wymiana nadana i odebrana. Od wersji 5 |
| `stx`, `srx` | `INTEGER` | Dodatnie numery nadany i odebrany. Od wersji 6 |
| `state` | `TEXT` | Region korespondenta. Od wersji 6 |
| `cnty` | `TEXT` | hrabstwo korespondenta (ADIF `CNTY`), np. `CT,HARTFORD`, bez spacji na brzegach; NULL = brak. Od wersji 6 |
| `operator` | `TEXT` | operator; NULL = brak operatora (ADIF: operatorem jest stacja) |
| `grid` | `TEXT` | lokator korespondenta (ADIF `GRIDSQUARE`): Maidenhead, 2, 4, 6 albo 8 znaków, wielkimi literami; NULL = brak. Od wersji 2 |
| `name` | `TEXT` | imię korespondenta (ADIF `NAME`), bez spacji na brzegach; NULL = brak |
| `qth` | `TEXT` | QTH korespondenta (ADIF `QTH`), bez spacji na brzegach; NULL = brak |
| `comment` | `TEXT` | komentarz do QSO (ADIF `COMMENT`), jeden wiersz bez spacji na brzegach; NULL = brak |
| `tx_pwr` | `REAL` | moc nadawania w watach (ADIF `TX_PWR`), liczba nieujemna; NULL = brak. Należy tylko do QSO: profil jej nie ma |
| `prop_mode` | `TEXT` | propagacja (ADIF `PROP_MODE`): kod ze słownika ADIF 3.1.8 wielkimi literami, np. `SAT`, `ES`; NULL = brak. W wersji 8, jak cztery następne kolumny |
| `sat_name` | `TEXT` | nazwa satelity (ADIF `SAT_NAME`), np. `RS-44`, bez spacji na brzegach; NULL = brak |
| `band_rx` | `TEXT` | pasmo odbioru (ADIF `BAND_RX`), zapis jak `band`; NULL = to samo co nadawania albo nieznane |
| `freq_rx` | `INTEGER` | częstotliwość odbioru w Hz (ADIF `FREQ_RX`); NULL = brak |
| `vucc_grids` | `TEXT` | lokatory korespondenta na granicy pól (ADIF `VUCC_GRIDS`), np. `JO90,JO91`; NULL = brak |
| `sfi` | `INTEGER` | SFI w chwili QSO (ADIF `SFI`, 0–300); NULL = brak |
| `k_index` | `INTEGER` | Indeks K w chwili QSO (ADIF `K_INDEX`, 0–9) |
| `a_index` | `INTEGER` | Dobowy indeks A (ADIF `A_INDEX`, 0–400) |
| `sota_ref` | `TEXT` | referencja SOTA korespondenta (ADIF `SOTA_REF`), np. `OK/KR-001`; NULL = brak. Od wersji 3 |
| `pota_ref` | `TEXT` | referencje POTA korespondenta (ADIF `POTA_REF`), np. `SP-0001`, kilka po przecinku bez spacji; NULL = brak. Od wersji 3 |
| `wwff_ref` | `TEXT` | referencja WWFF korespondenta (ADIF `WWFF_REF`), np. `SPFF-0001`; NULL = brak. Od wersji 3 |
| `iota` | `TEXT` | referencja IOTA korespondenta (ADIF `IOTA`), np. `EU-024`; NULL = brak. Od wersji 3 |
| `dxcc` | `INTEGER` | kraj DXCC korespondenta (ADIF `DXCC`), numer 1–999, np. 230 = Niemcy; 0 = stacja poza podmiotem DXCC, np. `/MM`; NULL = nieustalony. Nazwy kraju baza nie przechowuje: daje ją lista krajów, a pole ADIF `COUNTRY` jest pomijane w imporcie i eksporcie. Od wersji 4 |
| `cont` | `TEXT` | kontynent (ADIF `CONT`): `AF`, `AN`, `AS`, `EU`, `NA`, `OC`, `SA`; NULL = brak. Od wersji 4 |
| `cqz` | `INTEGER` | strefa CQ (ADIF `CQZ`), 1–40; NULL = brak. Od wersji 4 |
| `ituz` | `INTEGER` | strefa ITU (ADIF `ITUZ`), 1–90; NULL = brak. Od wersji 4 |
| `lotw_qsl_rcvd`, `lotw_qslrdate` | `TEXT` | potwierdzenie LoTW (ADIF `LOTW_QSL_RCVD`, `LOTW_QSLRDATE`): `Y` i data `YYYYMMDD`; NULL = nieotrzymane. Od wersji 4 |
| `eqsl_qsl_rcvd`, `eqsl_qslrdate` | `TEXT` | potwierdzenie eQSL (ADIF `EQSL_QSL_RCVD`, `EQSL_QSLRDATE`), jak wyżej. Od wersji 4 |
| `qsl_rcvd`, `qslrdate` | `TEXT` | otrzymana karta QSL (ADIF `QSL_RCVD`, `QSLRDATE`): `Y`, `N`, `R` albo `I`, nigdy NULL, domyślnie `N` (nieotrzymana); program zapisuje teraz tylko `Y` i `N`. Data `YYYYMMDD` tylko przy `Y`; NULL = brak. Od wersji 4 |
| `qsl_sent`, `qslsdate` | `TEXT` | własna karta QSL (ADIF `QSL_SENT`, `QSLSDATE`): `N` niewysłana (domyślnie), `R` poproszono o kartę, `Q` w kolejce do druku, `Y` wysłana, `I` nie wysyłać; nigdy NULL. Data `YYYYMMDD` tylko przy `Y`; NULL = brak |
| `qsl_sent_via` | `TEXT` | droga wysłania własnej karty (ADIF `QSL_SENT_VIA`): `B` biuro, `D` direct, `E` elektronicznie; NULL = brak |
| `qsl_via` | `TEXT` | manager QSL korespondenta (ADIF `QSL_VIA`), dowolny tekst bez spacji na brzegach; NULL = brak |
| `lotw_qsl_sent`, `lotw_qslsdate` | `TEXT` | stan wysłania do LoTW (ADIF `LOTW_QSL_SENT`, `LOTW_QSLSDATE`): litera ADIF `Y`, `N`, `R`, `Q` albo `I` i data `YYYYMMDD`; NULL = brak pola („do wysłania”). W wersji 8 (schemat przed 1.0.0 zmienia się w miejscu) |
| `eqsl_qsl_sent`, `eqsl_qslsdate` | `TEXT` | stan wysłania do eQSL (ADIF `EQSL_QSL_SENT`, `EQSL_QSLSDATE`), jak wyżej |
| `clublog_qso_upload_status`, `clublog_qso_upload_date` | `TEXT` | stan wysłania do Club Log (ADIF `CLUBLOG_QSO_UPLOAD_STATUS`, `CLUBLOG_QSO_UPLOAD_DATE`): `Y`, `N` albo `M` (zmienione po wysłaniu) i data `YYYYMMDD`; NULL = brak pola („do wysłania”) |
| `adif_extra` | `TEXT` | dodatkowe pola ADIF z importu, których program nie obsługuje albo których wartości nie przyjął (np. lokator `JO9`): fragment ADIF bez typów, z długościami w bajtach UTF-8, pola rozdzielone spacją, w kolejności z pliku, np. `<NAME:4>Hans <QTH:6>Berlin`. Program ich nie edytuje i dopisuje je przy eksporcie ADIF po polach z kolumn, z pominięciem pól, które zapisał już z kolumn. NULL = brak. Od wersji 8 |
| pola stacji | (niżej) | **nadpisania**: NULL oznacza „dziedzicz z profilu” |

Indeksy: `qso_profile_id` (`profile_id`), `qso_time` (`qso_time`), `qso_call` (`call`), `qso_dxcc_band` (`dxcc`, `band`), `qso_cqz` (`cqz`).

## Znani operatorzy: `operator`

| Kolumna | Typ (SQLite) | Opis |
|---|---|---|
| `call` | `TEXT` | znak operatora (klucz główny) |

## Pobieranie potwierdzeń z serwisów: `service_sync`

Chwila ostatniego udanego pobrania potwierdzeń z serwisu (add-online-services). Jest w logu, a nie w ustawieniach programu, bo opisuje stan danych logu. Zapis następuje w tej samej transakcji co zapis pobranych potwierdzeń.

| Kolumna | Typ (SQLite) | Opis |
|---|---|---|
| `service` | `TEXT` | klucz serwisu, np. `eqsl` (klucz główny) |
| `last_download` | `TEXT` | data ostatniego udanego pobrania `YYYYMMDD` (UTC) |

## Pola stacji

Te same kolumny występują w `qso_profile`, `qso` i `qso_effective`. Ich nazwy odpowiadają polom ADIF.

| Kolumna | ADIF | SQLite | PostgreSQL | Znaczenie |
|---|---|---|---|---|
| `station_call` | `STATION_CALLSIGN` | `TEXT` | `text` | Znak stacji |
| `contest_id` | `CONTEST_ID` | `TEXT` | `text` | Identyfikator zawodów. Dziedziczony z profilu od wersji 7 |
| `my_grid` | `MY_GRIDSQUARE` | `TEXT` | `text` | Lokator |
| `my_vucc_grids` | `MY_VUCC_GRIDS` | `TEXT` | `text` | Lokatory graniczne, zapis jak `vucc_grids` |
| `my_city` | `MY_CITY` | `TEXT` | `text` | QTH |
| `my_dxcc` | `MY_DXCC` | `INTEGER` | `integer` | DXCC |
| `my_cq_zone` | `MY_CQ_ZONE` | `INTEGER` | `integer` | Strefa CQ |
| `my_itu_zone` | `MY_ITU_ZONE` | `INTEGER` | `integer` | Strefa ITU |
| `my_state` | `MY_STATE` | `TEXT` | `text` | Województwo |
| `my_cnty` | `MY_CNTY` | `TEXT` | `text` | Powiat |
| `my_sota_ref` | `MY_SOTA_REF` | `TEXT` | `text` | Referencja SOTA |
| `my_pota_ref` | `MY_POTA_REF` | `TEXT` | `text` | Referencja POTA |
| `my_wwff_ref` | `MY_WWFF_REF` | `TEXT` | `text` | Referencja WWFF |
| `my_iota` | `MY_IOTA` | `TEXT` | `text` | Referencja IOTA |
| `my_sig` | `MY_SIG` | `TEXT` | `text` | Inny program lub wydarzenie |
| `my_sig_info` | `MY_SIG_INFO` | `TEXT` | `text` | Referencja programu lub wydarzenia |

W QSO powiązanym z profilem program nie pozwala ich zmienić; nadpisanie powstaje tylko przy imporcie ADIF do wskazanego profilu.

## Widok `qso_effective` (zalecany sposób odczytu QSO)

Widok ma kolumny tabeli `qso` (bez zmian, także `tx_pwr`) i wszystkie pola stacji z **wartościami efektywnymi**:

```sql
COALESCE(qso.<pole>, qso_profile.<pole>) AS <pole>
```

Inne projekty powinny czytać QSO przez ten widok, a nie odtwarzać tej reguły samodzielnie. Żeby sprawdzić, czy pole QSO jest nadpisane, porównaj z tabelą `qso`: pole jest nadpisane, gdy `qso.<pole> IS NOT NULL`.

## Reguły zapisu, których pilnuje program

Te reguły nie są wymuszane przez bazę (poza kluczem obcym). Projekty, które zapisują do bazy, muszą je stosować same:

- Edycja zablokowanego profilu, przywracanie z niego danych i jego usunięcie są zabronione.
- Profil z powiązanymi QSO usuwa się jedną z dwóch ścieżek, w jednej transakcji:
  - **razem z QSO**: usunąć QSO profilu, potem profil;
  - **z zachowaniem QSO**: dla każdego pola stacji ustawić `qso.<pole> = COALESCE(qso.<pole>, profil.<pole>)`, ustawić `profile_id = NULL`, potem usunąć profil.
- Przywracanie danych z profilu: ustawić wszystkie pola stacji na NULL w QSO tego profilu.
- `grid` jest pusty (NULL) albo jest lokatorem Maidenhead: pary znaków `A–R`, `0–9`, `A–X`, `0–9`, czyli 2, 4, 6 albo 8 znaków, wielkimi literami.
- `vucc_grids` i `my_vucc_grids` są puste (NULL) albo mają dwa pola ze wspólną krawędzią lub cztery ze wspólnym narożnikiem: różne lokatory po 4 albo 6 znaków, wielkimi literami, po przecinku bez spacji. `vucc_grids` zawiera pole lokatora `grid`, a `my_vucc_grids` profilu pole jego `my_grid`, o ile te lokatory są podane.
- `freq_rx` nie leży w innym paśmie niż podane `band_rx`.
- Referencje korespondenta są puste (NULL) albo, wielkimi literami, w formacie:
  - `sota_ref`: `^[A-Z0-9]{1,4}/[A-Z]{2}-[0-9]{3}$`;
  - `pota_ref`: jedna albo kilka referencji `^[A-Z0-9]{1,4}-[0-9]{4,5}$` rozdzielonych przecinkiem bez spacji;
  - `wwff_ref`: `^[A-Z0-9]{1,4}FF-[0-9]{4}$`;
  - `iota`: `^(AF|AN|AS|EU|NA|OC|SA)-[0-9]{3}$`.
- Kraj DXCC zapisany w QSO nie zmienia się po aktualizacji listy krajów; przeliczenie uzupełnia tylko QSO z `dxcc` NULL, więc 0 zostaje.
- Potwierdzenie otrzymane ma `*_rcvd = 'Y'` i datę `YYYYMMDD`; nieotrzymane ma obie kolumny NULL (inne programy mogą zapisać `N`, które też znaczy „nieotrzymane”).
- Edycja zapisanego QSO nie zmienia `operator` ani `profile_id`.
