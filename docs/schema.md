# Schemat bazy logu (kontrakt)

Ten dokument opisuje schemat bazy logu w **wersji 2**. Schemat jest kontraktem z innymi projektami korzystającymi z tej samej bazy, na przykład z projektem WWW. Zmiana schematu wymaga nowej migracji i aktualizacji tego dokumentu.

- Migracje SQLite: `crates/core/migrations/sqlite/`
- Migracje PostgreSQL (planowane): `crates/core/migrations/postgres/`, z tą samą numeracją
- Uzasadnienie decyzji: `openspec/changes/archive/2026-12-17-add-log-core/design.md` (D4, D5, D7, D8) i `openspec/changes/add-workspace/design.md` (D7, wersja 2)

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
| `operator` | `TEXT` | operator; NULL = brak operatora (ADIF: operatorem jest stacja) |
| `grid` | `TEXT` | lokator korespondenta (ADIF `GRIDSQUARE`): Maidenhead, 2, 4, 6 albo 8 znaków, wielkimi literami; NULL = brak. Od wersji 2 |
| pola stacji | (niżej) | **nadpisania**: NULL oznacza „dziedzicz z profilu” |

Indeksy: `qso_profile_id` (`profile_id`), `qso_time` (`qso_time`), `qso_call` (`call`).

## Znani operatorzy: `operator`

| Kolumna | Typ (SQLite) | Opis |
|---|---|---|
| `call` | `TEXT` | znak operatora (klucz główny) |

## Pola stacji

Te same kolumny występują w `qso_profile`, `qso` i `qso_effective`. Ich nazwy odpowiadają polom ADIF.

| Kolumna | ADIF | SQLite | PostgreSQL | Znaczenie |
|---|---|---|---|---|
| `station_call` | `STATION_CALLSIGN` | `TEXT` | `text` | Znak stacji |
| `my_grid` | `MY_GRIDSQUARE` | `TEXT` | `text` | Lokator |
| `my_city` | `MY_CITY` | `TEXT` | `text` | QTH |
| `my_dxcc` | `MY_DXCC` | `INTEGER` | `integer` | DXCC |
| `my_cq_zone` | `MY_CQ_ZONE` | `INTEGER` | `integer` | Strefa CQ |
| `my_itu_zone` | `MY_ITU_ZONE` | `INTEGER` | `integer` | Strefa ITU |
| `my_state` | `MY_STATE` | `TEXT` | `text` | Województwo |
| `my_cnty` | `MY_CNTY` | `TEXT` | `text` | Powiat |
| `my_lat` | `MY_LAT` | `REAL` | `double precision` | Szerokość geograficzna |
| `my_lon` | `MY_LON` | `REAL` | `double precision` | Długość geograficzna |
| `my_altitude` | `MY_ALTITUDE` | `REAL` | `double precision` | Wysokość n.p.m. [m] |
| `my_sota_ref` | `MY_SOTA_REF` | `TEXT` | `text` | Referencja SOTA |
| `my_pota_ref` | `MY_POTA_REF` | `TEXT` | `text` | Referencja POTA |
| `my_wwff_ref` | `MY_WWFF_REF` | `TEXT` | `text` | Referencja WWFF |
| `my_iota` | `MY_IOTA` | `TEXT` | `text` | Referencja IOTA |
| `my_sig` | `MY_SIG` | `TEXT` | `text` | Inny program dyplomowy |
| `my_sig_info` | `MY_SIG_INFO` | `TEXT` | `text` | Referencja innego programu |
| `my_rig` | `MY_RIG` | `TEXT` | `text` | Sprzęt |
| `my_antenna` | `MY_ANTENNA` | `TEXT` | `text` | Antena |
| `tx_pwr` | `TX_PWR` | `REAL` | `double precision` | Moc [W] |

Współrzędne są w stopniach dziesiętnych (dodatnie na północ i wschód), wysokość w metrach, moc w watach.

## Widok `qso_effective` (zalecany sposób odczytu QSO)

Widok ma kolumny tabeli `qso` (bez zmian) i wszystkie pola stacji z **wartościami efektywnymi**:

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
- Edycja zapisanego QSO nie zmienia `operator` ani `profile_id`.
