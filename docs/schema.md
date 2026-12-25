# Schemat bazy logu (kontrakt)

Ten dokument opisuje schemat bazy logu w **wersji 8**. Schemat jest kontraktem z innymi projektami korzystającymi z tej samej bazy, na przykład z projektem WWW. Do pierwszego wydania programu zmiany schematu wprowadza się w miejscu, bez nowej wersji; po wydaniu każda będzie wymagać migracji. Zmiana schematu wymaga też aktualizacji tego dokumentu.

Kolumny czytaj po nazwach, a nie po pozycji: ich kolejność nie jest częścią kontraktu.

- Schemat SQLite: `crates/core/migrations/sqlite/0001_init.sql`
- Schemat PostgreSQL: `crates/core/migrations/postgres/0001_init.sql`, z tą samą numeracją, w schemacie bazy `public` ([postgresql.md](postgresql.md))
- Uzasadnienie decyzji: `openspec/changes/archive/2026-12-17-add-log-core/design.md` (D4, D5, D7, D8); kolejność kolumn i jeden plik: zmiana `reorder-qso-columns` (D1–D3)

## Konwencje typów

| Dane | SQLite | PostgreSQL | Uwagi |
|---|---|---|---|
| Identyfikator | `TEXT` | `uuid` | UUID v7 generowany przez aplikację, niezmienny przez cały czas życia rekordu |
| Czas | `TEXT` `YYYY-MM-DDTHH:MM:SSZ` | `timestamptz` | zawsze UTC |
| Częstotliwość | `INTEGER` | `bigint` | w hercach |
| Numery łączności `stx`, `srx` | `INTEGER` | `bigint` | |
| Moc | `REAL` | `double precision` | w watach |
| Pozostałe liczby | `INTEGER` | `integer` | |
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

| Wersja | Plik | Zmiany |
|---|---|---|
| 8 | `0001_init.sql` | pełny schemat. Wersje 1–7 istniały tylko w czasie prac przed pierwszym wydaniem; program nie otwiera takich logów |

Logi utworzone w wersji 8 przed uporządkowaniem kolumn mają te same kolumny w innej kolejności.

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

Kolumny są w grupach, w kolejności ze schematu. Widok `qso_effective` ma tę samą kolejność.

| Kolumna | Typ (SQLite) | Opis |
|---|---|---|
| `id` | `TEXT` | UUID v7 |
| `profile_id` | `TEXT` | Profil QSO; NULL po usunięciu profilu z zachowaniem QSO. Klucz obcy `ON DELETE RESTRICT` |
| **Łączność** | | |
| `call` | `TEXT` | znak korespondenta, wymagany |
| `qso_time` | `TEXT` | czas QSO (UTC), wymagany |
| `band` | `TEXT` | pasmo (np. `20M`): jedno z 33 pasm ADIF wielkimi literami; NULL = nieznane; wymagane jest `freq_hz` albo `band` |
| `freq_hz` | `INTEGER` | częstotliwość w Hz |
| `band_rx` | `TEXT` | pasmo odbioru (ADIF `BAND_RX`), zapis jak `band`; NULL = to samo co nadawania albo nieznane |
| `freq_rx` | `INTEGER` | częstotliwość odbioru w Hz (ADIF `FREQ_RX`); NULL = brak |
| `mode` | `TEXT` | emisja, wymagana |
| `rst_sent` | `TEXT` | RST nadany |
| `rst_rcvd` | `TEXT` | RST odebrany |
| `tx_pwr` | `REAL` | moc nadawania w watach (ADIF `TX_PWR`), liczba nieujemna; NULL = brak. Należy tylko do QSO: profil jej nie ma |
| `prop_mode` | `TEXT` | propagacja (ADIF `PROP_MODE`): jeden z 20 kodów słownika ADIF 3.1.8 wielkimi literami, np. `SAT`, `ES`; NULL = brak |
| `sat_name` | `TEXT` | nazwa satelity (ADIF `SAT_NAME`), np. `RS-44`, bez spacji na brzegach; NULL = brak |
| **Zawody** | | |
| `contest_id` | `TEXT` | identyfikator zawodów; pole stacji (niżej), dziedziczone z profilu |
| `stx` | `INTEGER` | numer nadany, od 0; NULL = brak |
| `stx_string` | `TEXT` | wymiana nadana |
| `srx` | `INTEGER` | numer odebrany, od 0; NULL = brak |
| `srx_string` | `TEXT` | wymiana odebrana |
| **Korespondent** | | |
| `name` | `TEXT` | imię korespondenta (ADIF `NAME`), bez spacji na brzegach; NULL = brak |
| `qth` | `TEXT` | QTH korespondenta (ADIF `QTH`), bez spacji na brzegach; NULL = brak |
| `grid` | `TEXT` | lokator korespondenta (ADIF `GRIDSQUARE`): Maidenhead, 2, 4, 6 albo 8 znaków, wielkimi literami; NULL = brak |
| `vucc_grids` | `TEXT` | lokatory korespondenta na granicy pól (ADIF `VUCC_GRIDS`), np. `JO90,JO91`; NULL = brak |
| `state` | `TEXT` | region korespondenta |
| `cnty` | `TEXT` | hrabstwo korespondenta (ADIF `CNTY`), np. `CT,HARTFORD`, bez spacji na brzegach; NULL = brak |
| `dxcc` | `INTEGER` | kraj DXCC korespondenta (ADIF `DXCC`), numer 0–999, np. 230 = Niemcy; 0 = stacja poza podmiotem DXCC, np. `/MM`; NULL = nieustalony. Nazwy kraju baza nie przechowuje: daje ją lista krajów, a pole ADIF `COUNTRY` jest pomijane w imporcie i eksporcie |
| `cont` | `TEXT` | kontynent (ADIF `CONT`): `AF`, `AN`, `AS`, `EU`, `NA`, `OC`, `SA`; NULL = brak |
| `cqz` | `INTEGER` | strefa CQ (ADIF `CQZ`), 1–40; NULL = brak |
| `ituz` | `INTEGER` | strefa ITU (ADIF `ITUZ`), 1–90; NULL = brak |
| **Referencje korespondenta** | | |
| `sota_ref` | `TEXT` | referencja SOTA korespondenta (ADIF `SOTA_REF`), np. `OK/KR-001`; NULL = brak |
| `pota_ref` | `TEXT` | referencje POTA korespondenta (ADIF `POTA_REF`), np. `SP-0001`, kilka po przecinku bez spacji; NULL = brak |
| `wwff_ref` | `TEXT` | referencja WWFF korespondenta (ADIF `WWFF_REF`), np. `SPFF-0001`; NULL = brak |
| `iota` | `TEXT` | referencja IOTA korespondenta (ADIF `IOTA`), np. `EU-024`; NULL = brak |
| **Notatka** | | |
| `comment` | `TEXT` | komentarz do QSO (ADIF `COMMENT`), jeden wiersz bez spacji na brzegach; NULL = brak |
| **Pogoda kosmiczna** | | |
| `sfi` | `INTEGER` | SFI w chwili QSO (ADIF `SFI`, 0–300); NULL = brak |
| `k_index` | `INTEGER` | Indeks K w chwili QSO (ADIF `K_INDEX`, 0–9) |
| `a_index` | `INTEGER` | Dobowy indeks A (ADIF `A_INDEX`, 0–400) |
| **Karta QSL** | | |
| `qsl_sent`, `qslsdate` | `TEXT` | własna karta QSL (ADIF `QSL_SENT`, `QSLSDATE`): `N` niewysłana (domyślnie), `R` poproszono o kartę, `Q` w kolejce do druku, `Y` wysłana, `I` nie wysyłać; nigdy NULL. Data `YYYYMMDD` tylko przy `Y`; NULL = brak |
| `qsl_sent_via` | `TEXT` | droga wysłania własnej karty (ADIF `QSL_SENT_VIA`): `B` biuro, `D` direct, `E` elektronicznie; NULL = brak |
| `qsl_via` | `TEXT` | manager QSL korespondenta (ADIF `QSL_VIA`), dowolny tekst bez spacji na brzegach; NULL = brak |
| `qsl_rcvd`, `qslrdate` | `TEXT` | otrzymana karta QSL (ADIF `QSL_RCVD`, `QSLRDATE`): `Y`, `N`, `R` albo `I`, nigdy NULL, domyślnie `N` (nieotrzymana); `R` = zamówiona, `I` = pomijana. Data `YYYYMMDD` tylko przy `Y`; NULL = brak |
| **LoTW** | | |
| `lotw_qsl_sent`, `lotw_qslsdate` | `TEXT` | stan wysłania do LoTW (ADIF `LOTW_QSL_SENT`, `LOTW_QSLSDATE`): litera ADIF `Y`, `N`, `R`, `Q` albo `I`, nigdy NULL, domyślnie `N` („do wysłania”), i data `YYYYMMDD`; NULL w dacie = brak |
| `lotw_qsl_rcvd`, `lotw_qslrdate` | `TEXT` | potwierdzenie LoTW (ADIF `LOTW_QSL_RCVD`, `LOTW_QSLRDATE`): `Y`, `N`, `R` albo `I`, nigdy NULL, domyślnie `N` (nieotrzymane). Data `YYYYMMDD` tylko przy `Y`; NULL = brak |
| **eQSL** | | |
| `eqsl_qsl_sent`, `eqsl_qslsdate` | `TEXT` | stan wysłania do eQSL (ADIF `EQSL_QSL_SENT`, `EQSL_QSLSDATE`), jak w LoTW |
| `eqsl_qsl_rcvd`, `eqsl_qslrdate` | `TEXT` | potwierdzenie eQSL (ADIF `EQSL_QSL_RCVD`, `EQSL_QSLRDATE`), jak w LoTW |
| **Club Log** | | |
| `clublog_qso_upload_status`, `clublog_qso_upload_date` | `TEXT` | stan wysłania do Club Log (ADIF `CLUBLOG_QSO_UPLOAD_STATUS`, `CLUBLOG_QSO_UPLOAD_DATE`): `Y`, `N` albo `M` (zmienione po wysłaniu) i data `YYYYMMDD`; NULL = „do wysłania”, bo `N` znaczy tu „nie wysyłać” |
| **Własna stacja** | | |
| `operator` | `TEXT` | operator; NULL = brak operatora (ADIF: operatorem jest stacja) |
| `station_call`, `my_*` | (niżej) | pola stacji, **nadpisania**: NULL oznacza „dziedzicz z profilu” |
| **Dodatkowe pola ADIF** | | |
| `adif_extra` | `TEXT` | dodatkowe pola ADIF z importu, których program nie obsługuje albo których wartości nie przyjął (np. lokator `JO9`): fragment ADIF bez typów, z długościami w bajtach UTF-8, pola rozdzielone spacją, w kolejności z pliku, np. `<NAME:4>Hans <QTH:6>Berlin`. Program ich nie edytuje i dopisuje je przy eksporcie ADIF po polach z kolumn, z pominięciem pól, które zapisał już z kolumn. NULL = brak |

Indeksy: `qso_profile_id` (`profile_id`), `qso_time` (`qso_time`), `qso_call` (`call`), `qso_dxcc_band` (`dxcc`, `band`), `qso_cqz` (`cqz`), `qso_call_band_profile` (`call`, `band`, `profile_id`), `qso_profile_call` (`profile_id`, `call`).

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
| `contest_id` | `CONTEST_ID` | `TEXT` | `text` | Identyfikator zawodów. Dziedziczony z profilu |
| `my_grid` | `MY_GRIDSQUARE` | `TEXT` | `text` | Lokator |
| `my_vucc_grids` | `MY_VUCC_GRIDS` | `TEXT` | `text` | Lokatory graniczne, zapis jak `vucc_grids` |
| `my_city` | `MY_CITY` | `TEXT` | `text` | QTH |
| `my_dxcc` | `MY_DXCC` | `INTEGER` | `integer` | DXCC, 0–999 |
| `my_cq_zone` | `MY_CQ_ZONE` | `INTEGER` | `integer` | Strefa CQ, 1–40 |
| `my_itu_zone` | `MY_ITU_ZONE` | `INTEGER` | `integer` | Strefa ITU, 1–90 |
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

## Listy i zakresy, których pilnuje baza

Zapis wartości spoza listy albo zakresu kończy się błędem `CHECK`, a wszystkie tabele są `STRICT`, więc tekst w kolumnie liczbowej też jest błędem. Listy obejmują tylko wielkie litery.

| Kolumny | Dozwolone wartości | NULL |
|---|---|---|
| `band`, `band_rx` | 33 pasma ADIF | tak |
| `prop_mode` | 20 kodów propagacji ADIF | tak |
| `cont` | `AF`, `AN`, `AS`, `EU`, `NA`, `OC`, `SA` | tak, kontynent nieznany |
| `dxcc`, `my_dxcc` | 0–999 | tak |
| `cqz`, `my_cq_zone` | 1–40 | tak |
| `ituz`, `my_itu_zone` | 1–90 | tak |
| `stx`, `srx` | od 0 | tak |
| `qsl_rcvd`, `lotw_qsl_rcvd`, `eqsl_qsl_rcvd` | `Y`, `N`, `R`, `I` | nie, domyślnie `N` |
| `qsl_sent`, `lotw_qsl_sent`, `eqsl_qsl_sent` | `Y`, `N`, `R`, `Q`, `I` | nie, domyślnie `N` |
| `clublog_qso_upload_status` | `Y`, `N`, `M` | tak, „do wysłania” |

Zakresy pól `my_*` obowiązują w `qso` i `qso_profile`.

## Powiadomienia o zmianach (tylko PostgreSQL)

Triggery na `qso`, `qso_profile` i `operator` wysyłają po każdym poleceniu `INSERT`, `UPDATE` i `DELETE`, które zmieniło wiersze, powiadomienie `NOTIFY` na kanał `oxilog_log`. Otwarte kopie programu pokazują dzięki niemu cudze zmiany od razu. Inny program nie musi nic robić, a jeśli sam chce śledzić zmiany, wystarczy mu `LISTEN oxilog_log`. Treść to JSON:

| Pole | Znaczenie |
|---|---|
| `schema` | Schemat bazy z logiem, zwykle `public` |
| `table` | `qso`, `qso_profile` albo `operator` |
| `op` | `insert`, `update` albo `delete` |
| `client` | Parametr sesji `oxilog.client` nadawcy; OxiLog rozpoznaje po nim własne zmiany, w innych programach jest pusty |
| `ids` | Identyfikatory zmienionych wierszy, najwyżej 50; `operator` ich nie ma |
| `reload` | `true` zamiast `ids`, gdy zmian jest więcej: log trzeba wczytać od nowa |

Masowy zapis wieloma poleceniami może w swojej transakcji wykonać `SET LOCAL oxilog.bulk = 'on'`. Triggery wtedy milczą, a program na końcu sam wysyła jedno powiadomienie z polami `schema`, `client` i `reload`.

## Reguły zapisu, których pilnuje program

Te reguły nie są wymuszane przez bazę (poza kluczem obcym). Projekty, które zapisują do bazy, muszą je stosować same:

- Edycja zablokowanego profilu, przywracanie z niego danych i jego usunięcie są zabronione.
- Profil z powiązanymi QSO usuwa się jedną z dwóch ścieżek, w jednej transakcji:
  - **razem z QSO**: usunąć QSO profilu, potem profil;
  - **z zachowaniem QSO**: dla każdego pola stacji ustawić `qso.<pole> = COALESCE(qso.<pole>, profil.<pole>)`, ustawić `profile_id = NULL`, potem usunąć profil.
- Przywracanie danych z profilu: ustawić wszystkie pola stacji na NULL w QSO tego profilu.
- `grid` jest pusty (NULL) albo jest lokatorem Maidenhead: pary znaków `A–R`, `0–9`, `A–X`, `0–9`, czyli 2, 4, 6 albo 8 znaków, wielkimi literami.
- `vucc_grids` i `my_vucc_grids` są puste (NULL) albo mają dwa pola ze wspólną krawędzią lub cztery ze wspólnym narożnikiem: różne lokatory po 4 albo 6 znaków, wielkimi literami, po przecinku bez spacji. `vucc_grids` zawiera pole lokatora `grid`, a `my_vucc_grids` profilu pole jego `my_grid`, o ile te lokatory są podane.
- `freq_hz` nie leży w innym paśmie niż podane `band`, a `freq_rx` w innym niż podane `band_rx`. Częstotliwość spoza wszystkich pasm ADIF jest dozwolona.
- Referencje korespondenta są puste (NULL) albo, wielkimi literami, w formacie:
  - `sota_ref`: `^[A-Z0-9]{1,4}/[A-Z]{2}-[0-9]{3}$`;
  - `pota_ref`: jedna albo kilka referencji `^[A-Z0-9]{1,4}-[0-9]{4,5}$` rozdzielonych przecinkiem bez spacji;
  - `wwff_ref`: `^[A-Z0-9]{1,4}FF-[0-9]{4}$`;
  - `iota`: `^(AF|AN|AS|EU|NA|OC|SA)-[0-9]{3}$`.
- Kraj DXCC zapisany w QSO nie zmienia się po aktualizacji listy krajów; przeliczenie uzupełnia tylko QSO z `dxcc` NULL, więc 0 zostaje.
- Potwierdzenie otrzymane ma `*_rcvd = 'Y'` i datę `YYYYMMDD`; przy `N`, `R` i `I` data jest NULL. W dyplomach liczy się tylko `Y`.
- Edycja zapisanego QSO nie zmienia `operator` ani `profile_id`.
