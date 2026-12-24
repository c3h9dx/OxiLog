# Przegląd schematu OxiLog względem ADIF 3.1.8

## Zakres i źródła

Porównanie obejmuje wydanie ADIF 3.1.8 z 12 października 2026. Pełną listę nazw sprawdziłem w oficjalnym eksporcie tabel i w tabelach HTML specyfikacji. CSV zawiera **181 pól rekordu QSO i 5 pozycji nagłówka**, w tym pozycje tylko do importu, takie jak `GUEST_OP` i `VE_PROV`. `USERDEFn` to rodzina deklaracji nagłówkowych. Nazwy pól użytkownika i pól aplikacyjnych `APP_…` tworzą listy otwarte. [Specyfikacja ADIF 3.1.8](https://adif.org.uk/318/ADIF_318.htm) · [Oficjalny pakiet danych](https://adif.org.uk/318/resources)

Schemat SQLite odtworzyłem w pamięci, stosując migracje 1–8 (stan po zmianie `add-vucc-award`, 22 grudnia 2026). Typy pochodzą z `PRAGMA table_info`, a mapowania z implementacji odczytu i zapisu ADI. Bieżący eksport OxiLog deklaruje wersję **3.1.5**. [Migracje SQLite](../crates/core/migrations/sqlite) · [Mapowanie ADIF](../crates/core/src/adif/map.rs) · [Pola stacji](../crates/core/src/station_fields.rs) · [Nagłówek eksportu](../crates/core/src/adif.rs)

[CSV do review](review-adif-3.1.8.csv) używa UTF-8 z BOM i separatora średnikowego. Kolumna „Komentarz” jest na uwagi z review. Kolumny za „Komentarzem” opisują, jak z pola korzysta program: „Import i eksport ADIF”, „Callbook (QRZ.com, HamQTH)”, „LoTW”, „eQSL”, „Club Log” i „Inne użycie w programie”. Opisują stan kodu, a nie możliwości serwisów. Pusta komórka znaczy, że program nie używa tam pola. Pusta komórka mapowania oznacza brak dedykowanej kolumny. „Format ADIF” opisuje zapis zewnętrzny. „Typ SQLite” to typ deklarowany w bazie, wspólny dla obu tabel, gdy występuje w obu.

## Pokrycie

| Zakres | Z odpowiednikiem | Pozostałe |
|---|---:|---:|
| 181 pól ADIF rekordu QSO | 74 mapowania do kolumn `qso` | 107 bez dedykowanej kolumny |
| 75 kolumn `qso` | 72 | 3 techniczne lub zbiorcze |
| 25 kolumn `qso_profile` | 22 | 3 wewnętrzne |

`QSO_DATE` i `TIME_ON` tworzą `qso_time`, a `MODE` i `SUBMODE` korzystają z `mode`. Dlatego 74 tagi odpowiadają 72 kolumnom. `SFI`, `K_INDEX` i `A_INDEX` mają kolumny `sfi`, `k_index` i `a_index` (add-qso-space-weather); program dopisuje je przy zapisie QSO z New QSO i WSJT-X, a import przenosi tylko wartości z pliku. Sześć kolumn poza bezpośrednim mapowaniem to `qso.id`, `qso.profile_id`, `qso.adif_extra` oraz `qso_profile.id`, `qso_profile.name` i `qso_profile.locked`.

`NAME`, `QTH` i `COMMENT` mają kolumny `name`, `qth` i `comment`. Stany i daty wysłania do LoTW, eQSL i Club Log mają sześć własnych kolumn, a własna karta QSL cztery (add-qsl-card-sending). Pola QSO bez dedykowanej kolumny, np. `NOTES`, `SAT_MODE` i `TIME_OFF`, mogą być zachowywane w `qso.adif_extra` przy imporcie ADI. Kontener przechowuje nazwę i wartość bez oryginalnego wskaźnika typu. Przy eksporcie wartość z kolumny ma pierwszeństwo, jeśli występuje pod tą samą nazwą. OxiLog generuje cztery pola nagłówkowe: `ADIF_VER`, `CREATED_TIMESTAMP`, `PROGRAMID` i `PROGRAMVERSION`. Deklaracje nagłówka `USERDEFn` z importowanego pliku nie są odtwarzane w eksporcie.

## Pola w serwisach

Szczegóły każdego pola są w CSV. Zestawienie obejmuje tylko to, co robi program.

| Serwis | Pola |
|---|---|
| QRZ.com, HamQTH | Zapytanie po `CALL`. Wynik uzupełnia puste `NAME`, `QTH` i `GRIDSQUARE` w New QSO. |
| LoTW, wysyłka | `CALL`, `QSO_DATE`, `TIME_ON`, `BAND`, `BAND_RX`, `FREQ`, `FREQ_RX`, `MODE`, `SUBMODE`, `PROP_MODE`, `SAT_NAME`, `STATION_CALLSIGN`, `MY_GRIDSQUARE`, `MY_DXCC`, `MY_CQ_ZONE`, `MY_ITU_ZONE`, `MY_IOTA`, `MY_STATE`, `MY_CNTY`. Pola własnej stacji służą też do wyboru lokalizacji TQSL. |
| eQSL, wysyłka | `CALL`, `QSO_DATE`, `TIME_ON`, `BAND`, `FREQ`, `MODE`, `SUBMODE`, `RST_SENT`, `PROP_MODE`. `STATION_CALLSIGN` musi być równy loginowi, ale nie jest wysyłany. |
| Club Log, wysyłka | `CALL`, `QSO_DATE`, `TIME_ON`, `BAND`, `FREQ`, `MODE`, `SUBMODE`, `RST_SENT`, `RST_RCVD`, `GRIDSQUARE`, `QSL_RCVD`, `QSLRDATE`, `LOTW_QSL_RCVD`, `LOTW_QSLRDATE`. `STATION_CALLSIGN` wskazuje log. |
| LoTW i eQSL, pobieranie | Dopasowanie po `CALL`, paśmie, grupie emisji i czasie (±30 min). Zmienia status i datę potwierdzenia danego serwisu. LoTW zastępuje też `DXCC`, `CQZ` i `ITUZ`, a puste `GRIDSQUARE`, `STATE`, `CNTY`, `IOTA`, `PROP_MODE`, `SAT_NAME` i `VUCC_GRIDS` uzupełnia ([lotw.md](lotw.md)). |

**Propagacja i odbiór:** `PROP_MODE`, `SAT_NAME`, `BAND_RX` i `FREQ_RX` mają kolumny (`add-vucc-award`), więc trafiają do rekordu dla LoTW, a `PROP_MODE` także do eQSL. Rekord wysyłki powstaje tylko z kolumn, bez `adif_extra`, dlatego wartość, której import nie przyjął (np. nieznany kod propagacji), nadal nie jest wysyłana.

## Odwzorowania wymagające decyzji

| Pole lub grupa | ADIF 3.1.8 | OxiLog i skutki dla review |
|---|---|---|
| `STX`, `SRX` | Liczby całkowite od 0 | Kolumny i walidacja zapisu wymagają liczby dodatniej. Import może zachować 0 jako wartość dodatkową. Można dopuścić edycję zera przy zachowaniu dodatniej numeracji zawodów. |
| `DXCC`, `MY_DXCC` | Kod `0` oznacza stację poza podmiotem DXCC | Import i Edycja QSO przyjmują `DXCC` 0–999; NULL oznacza nieustalony kraj, a 0 nie liczy się jako kraj w dyplomach i zawodach. `MY_DXCC` korzysta z osobnego, ogólnego parsera liczby całkowitej. |
| `POTA_REF`, `MY_POTA_REF` | Lista może zawierać referencję z lokalizacją, np. `VE-5082@CA-AB` | Walidator `POTA_REF` przyjmuje referencje bez sufiksu `@…`. Wartość odrzucona może wrócić z `adif_extra`. `MY_POTA_REF` jest obsługiwane przez ogólny parser tekstu pól stacji. |
| `MODE`, `SUBMODE` | Odrębne wartości, podemisja zależna od emisji | Import zapisuje w `mode` niepuste `SUBMODE`, a bez niego `MODE`; USB, LSB i ogólne SSB zostają bez zmian. Eksport zamienia `mode` na parę `MODE`/`SUBMODE` jedną funkcją (`band::adif_mode`): USB → `SSB` + `USB`, FT4 → `MFSK` + `FT4`, ogólne SSB bez `SUBMODE`. Wstęga nie jest wnioskowana z pasma. |
| Pola `*_QSL_RCVD`, `QSL_RCVD` i daty | Standard przewiduje więcej stanów niż Y oraz odrębne reguły dat | Zapis typowany używa Y lub NULL, a w `QSL_RCVD` Y lub N (`QSL_RCVD` N z importu jest przyjęte). Pozostałe wartości i daty bez zaliczonego potwierdzenia mogą być zachowane w `adif_extra`. Jeżeli mają służyć do filtrów, potrzebny jest model stanów. |
| `GRIDSQUARE_EXT`, `MY_GRIDSQUARE_EXT` | Odrębne dopełnienie lokatora | Brak dedykowanych kolumn. Obecne kolumny odpowiadają bazowym lokatorom do 8 znaków. Wykorzystanie dłuższych lokatorów w obliczeniach wymaga złożenia obu części. |
| `QSO_DATE_OFF`, `TIME_OFF` | Koniec QSO | OxiLog typuje tylko początek QSO. Dedykowane kolumny mają uzasadnienie, jeśli program ma liczyć czas QSO lub filtrować te wartości. |
| Dodatkowe pola, w tym `*_INTL` | ADIF przewiduje dane międzynarodowe i pola niestandardowe. Typy Intl są dostępne w ADX | OxiLog odczytuje i zapisuje ADI. `adif_extra` zachowuje treść pól niemapowanych, ale nie odtwarza wskaźników typu ani deklaracji nagłówka. |

## Optymalizacja do rozważenia

1. **Zachować dziedziczenie profilu i nadpisania.** Powtórzenie nazw 22 kolumn w obu tabelach realizuje dwie funkcje. W profilu leży wartość domyślna, w QSO ewentualne nadpisanie. `qso_effective` daje spójny odczyt. Przeniesienie nadpisań do osobnej tabeli warto rozważyć po pomiarze rozmiaru bazy i kosztu zapytań.
2. **Najpierw zweryfikować zgodność formatów.** Dodać próby importu i ponownego eksportu dla serialu 0, POTA z lokalizacją i podemisji SSB. Dedykowane kolumny warto dodawać dla danych, które OxiLog pokazuje, edytuje, filtruje albo wykorzystuje do obliczeń.
3. **Zmierzyć indeksy z nakładającymi się prefiksami.** `qso_profile_id(profile_id)` jest prefiksem `qso_profile_call(profile_id, call)`, a `qso_call(call)` jest prefiksem `qso_call_band_profile(call, band, profile_id)`. Węższy indeks może być tańszy dla części odczytów, a każdy indeks kosztuje zapis. Przed usunięciem porównać `EXPLAIN QUERY PLAN` i czasy filtrowania profilu, Last QSO, wykrywania duplikatów i importu.
4. **Zachować jeden czas UTC i częstotliwość w całkowitych Hz.** Obecna reprezentacja nadaje się do sortowania czasu i porównywania częstotliwości. Pole końca QSO lub częstotliwość RX oznaczają odrębne dane i mogą dostać własne kolumny, gdy funkcja ich potrzebuje.
5. **Zmierzyć zawartość `adif_extra` na reprezentatywnej kopii logu.** Częstość tagów i rozmiar danych dodatkowych pomogą zdecydować, które pola mają uzasadnienie jako osobne kolumny. Jeżeli celem jest wierna wymiana niestandardowych danych, osobną decyzją jest sposób przechowywania wskaźników typu i deklaracji nagłówka.

Przegląd obejmuje strukturę i kod mapowania. Pomiary wydajności i analiza zawartości logów użytkownika są poza zakresem tych wyników.

## Inwentarz kolumn

`PK*` oznacza zadeklarowany klucz główny. Migracje dla tych kolumn `TEXT PRIMARY KEY` nie deklarują osobnego `NOT NULL`. Aplikacja przy tworzeniu podaje UUID. „—” oznacza brak dedykowanego odpowiednika w standardzie.

### `qso`

| Kolumna | SQLite | Null | Odpowiednik ADIF | Uwagi |
|---|---|---|---|---|
| `id` | TEXT | PK* | — | Wewnętrzny klucz QSO, UUID v7. |
| `profile_id` | TEXT | tak | — | Opcjonalny klucz obcy do profilu OxiLog. |
| `call` | TEXT | nie | `CALL` |  |
| `qso_time` | TEXT | nie | `QSO_DATE` + `TIME_ON` | UTC jako YYYY-MM-DDTHH:MM:SSZ, połączenie dwóch pól ADIF. |
| `freq_hz` | INTEGER | tak | `FREQ` | ADIF w MHz, baza w całkowitych Hz. |
| `band` | TEXT | tak | `BAND` | Tekst, np. 20M. Import może wyliczyć z częstotliwości. |
| `mode` | TEXT | nie | `MODE` + `SUBMODE` | Emisja lub podemisja, w tym USB, LSB i ogólne SSB. |
| `rst_sent` | TEXT | tak | `RST_SENT` |  |
| `rst_rcvd` | TEXT | tak | `RST_RCVD` |  |
| `operator` | TEXT | tak | `OPERATOR` |  |
| `station_call` | TEXT | tak | `STATION_CALLSIGN` | NULL dziedziczy z profilu. |
| `my_grid` | TEXT | tak | `MY_GRIDSQUARE` | NULL dziedziczy z profilu. |
| `my_city` | TEXT | tak | `MY_CITY` | NULL dziedziczy z profilu. |
| `my_dxcc` | INTEGER | tak | `MY_DXCC` | NULL dziedziczy z profilu. |
| `my_cq_zone` | INTEGER | tak | `MY_CQ_ZONE` | NULL dziedziczy z profilu. |
| `my_itu_zone` | INTEGER | tak | `MY_ITU_ZONE` | NULL dziedziczy z profilu. |
| `my_state` | TEXT | tak | `MY_STATE` | NULL dziedziczy z profilu. |
| `my_cnty` | TEXT | tak | `MY_CNTY` | NULL dziedziczy z profilu. |
| `my_lat` | REAL | tak | `MY_LAT` | Stopnie dziesiętne w SQLite. ADIF używa półkuli, stopni i minut. NULL dziedziczy z profilu. |
| `my_lon` | REAL | tak | `MY_LON` | Stopnie dziesiętne w SQLite. ADIF używa półkuli, stopni i minut. NULL dziedziczy z profilu. |
| `my_altitude` | REAL | tak | `MY_ALTITUDE` | NULL dziedziczy z profilu. |
| `my_sota_ref` | TEXT | tak | `MY_SOTA_REF` | NULL dziedziczy z profilu. |
| `my_pota_ref` | TEXT | tak | `MY_POTA_REF` | NULL dziedziczy z profilu. |
| `my_wwff_ref` | TEXT | tak | `MY_WWFF_REF` | NULL dziedziczy z profilu. |
| `my_iota` | TEXT | tak | `MY_IOTA` | NULL dziedziczy z profilu. |
| `my_sig` | TEXT | tak | `MY_SIG` | NULL dziedziczy z profilu. |
| `my_sig_info` | TEXT | tak | `MY_SIG_INFO` | NULL dziedziczy z profilu. |
| `my_rig` | TEXT | tak | `MY_RIG` | NULL dziedziczy z profilu. |
| `my_antenna` | TEXT | tak | `MY_ANTENNA` | NULL dziedziczy z profilu. |
| `tx_pwr` | REAL | tak | `TX_PWR` | Moc w watach. NULL dziedziczy z profilu. |
| `grid` | TEXT | tak | `GRIDSQUARE` | Maidenhead 2/4/6/8 znaków. |
| `sota_ref` | TEXT | tak | `SOTA_REF` |  |
| `pota_ref` | TEXT | tak | `POTA_REF` | Lista po przecinku. Walidator nie przyjmuje zapisu @lokalizacja. |
| `wwff_ref` | TEXT | tak | `WWFF_REF` |  |
| `iota` | TEXT | tak | `IOTA` |  |
| `dxcc` | INTEGER | tak | `DXCC` | Import typowany ogranicza do 0–999; 0 to stacja poza podmiotem DXCC. `COUNTRY` nie ma kolumny i jest pomijane. |
| `cont` | TEXT | tak | `CONT` |  |
| `cqz` | INTEGER | tak | `CQZ` |  |
| `ituz` | INTEGER | tak | `ITUZ` |  |
| `lotw_qsl_rcvd` | TEXT | tak | `LOTW_QSL_RCVD` | Y albo NULL w zapisie typowanym. |
| `lotw_qslrdate` | TEXT | tak | `LOTW_QSLRDATE` | YYYYMMDD, zapis typowany powiązany z otrzymanym potwierdzeniem. |
| `eqsl_qsl_rcvd` | TEXT | tak | `EQSL_QSL_RCVD` | Y albo NULL w zapisie typowanym. |
| `eqsl_qslrdate` | TEXT | tak | `EQSL_QSLRDATE` | YYYYMMDD, zapis typowany powiązany z otrzymanym potwierdzeniem. |
| `qsl_rcvd` | TEXT | nie | `QSL_RCVD` | Y, N, R albo I, domyślnie N. Zapis typowany używa Y i N. |
| `qslrdate` | TEXT | tak | `QSLRDATE` | YYYYMMDD, zapis typowany powiązany z otrzymanym potwierdzeniem. |
| `stx_string` | TEXT | tak | `STX_STRING` |  |
| `srx_string` | TEXT | tak | `SRX_STRING` |  |
| `stx` | INTEGER | tak | `STX` | OxiLog wymaga wartości dodatniej. |
| `srx` | INTEGER | tak | `SRX` | OxiLog wymaga wartości dodatniej. |
| `state` | TEXT | tak | `STATE` |  |
| `contest_id` | TEXT | tak | `CONTEST_ID` | Nadpisanie wartości profilu. |
| `name` | TEXT | tak | `NAME` | Uzupełniane z callbooka. |
| `qth` | TEXT | tak | `QTH` | Uzupełniane z callbooka. |
| `comment` | TEXT | tak | `COMMENT` | Notatka w SOTA CSV. |
| `sfi` | INTEGER | tak | `SFI` | 0–300. |
| `k_index` | INTEGER | tak | `K_INDEX` | 0–9. |
| `a_index` | INTEGER | tak | `A_INDEX` | 0–400. |
| `lotw_qsl_sent` | TEXT | tak | `LOTW_QSL_SENT` | Y, N, R, Q albo I. |
| `lotw_qslsdate` | TEXT | tak | `LOTW_QSLSDATE` | YYYYMMDD. |
| `eqsl_qsl_sent` | TEXT | tak | `EQSL_QSL_SENT` | Y, N, R, Q albo I. |
| `eqsl_qslsdate` | TEXT | tak | `EQSL_QSLSDATE` | YYYYMMDD. |
| `clublog_qso_upload_status` | TEXT | tak | `CLUBLOG_QSO_UPLOAD_STATUS` | Y, N albo M. |
| `clublog_qso_upload_date` | TEXT | tak | `CLUBLOG_QSO_UPLOAD_DATE` | YYYYMMDD. |
| `qsl_sent` | TEXT | nie | `QSL_SENT` | Własna karta: N (domyślnie), R, Q, Y albo I. |
| `qslsdate` | TEXT | tak | `QSLSDATE` | YYYYMMDD, tylko przy `qsl_sent` Y. |
| `qsl_sent_via` | TEXT | tak | `QSL_SENT_VIA` | B, D albo E. |
| `qsl_via` | TEXT | tak | `QSL_VIA` | Manager QSL, dowolny tekst. |
| `cnty` | TEXT | tak | `CNTY` | Uzupełniane z LoTW. |
| `prop_mode` | TEXT | tak | `PROP_MODE` | Kod ze słownika ADIF, wielkimi literami. |
| `sat_name` | TEXT | tak | `SAT_NAME` |  |
| `band_rx` | TEXT | tak | `BAND_RX` | Jak `band`. |
| `freq_rx` | INTEGER | tak | `FREQ_RX` | ADIF w MHz, baza w całkowitych Hz. |
| `vucc_grids` | TEXT | tak | `VUCC_GRIDS` | Dwa albo cztery sąsiednie pola, po przecinku. |
| `my_vucc_grids` | TEXT | tak | `MY_VUCC_GRIDS` | Jak `vucc_grids`. NULL dziedziczy z profilu. |
| `adif_extra` | TEXT | tak | — | Kontener na wiele dodatkowych wartości z ADI. |

### `qso_profile`

| Kolumna | SQLite | Null | Odpowiednik ADIF | Uwagi |
|---|---|---|---|---|
| `id` | TEXT | PK* | — | Wewnętrzny klucz profilu, UUID v7. |
| `name` | TEXT | nie | — | Etykieta profilu. ADIF NAME oznacza imię operatora korespondenta. |
| `locked` | INTEGER | nie | — | Flaga wewnętrzna 0/1 określająca blokadę edycji profilu. |
| `station_call` | TEXT | nie | `STATION_CALLSIGN` |  |
| `my_grid` | TEXT | tak | `MY_GRIDSQUARE` |  |
| `my_vucc_grids` | TEXT | tak | `MY_VUCC_GRIDS` | Jak `vucc_grids`. |
| `my_city` | TEXT | tak | `MY_CITY` |  |
| `my_dxcc` | INTEGER | tak | `MY_DXCC` |  |
| `my_cq_zone` | INTEGER | tak | `MY_CQ_ZONE` |  |
| `my_itu_zone` | INTEGER | tak | `MY_ITU_ZONE` |  |
| `my_state` | TEXT | tak | `MY_STATE` |  |
| `my_cnty` | TEXT | tak | `MY_CNTY` |  |
| `my_lat` | REAL | tak | `MY_LAT` | Stopnie dziesiętne w SQLite. ADIF używa półkuli, stopni i minut. |
| `my_lon` | REAL | tak | `MY_LON` | Stopnie dziesiętne w SQLite. ADIF używa półkuli, stopni i minut. |
| `my_altitude` | REAL | tak | `MY_ALTITUDE` |  |
| `my_sota_ref` | TEXT | tak | `MY_SOTA_REF` |  |
| `my_pota_ref` | TEXT | tak | `MY_POTA_REF` |  |
| `my_wwff_ref` | TEXT | tak | `MY_WWFF_REF` |  |
| `my_iota` | TEXT | tak | `MY_IOTA` |  |
| `my_sig` | TEXT | tak | `MY_SIG` |  |
| `my_sig_info` | TEXT | tak | `MY_SIG_INFO` |  |
| `my_rig` | TEXT | tak | `MY_RIG` |  |
| `my_antenna` | TEXT | tak | `MY_ANTENNA` |  |
| `tx_pwr` | REAL | tak | `TX_PWR` | Moc w watach. |
| `contest_id` | TEXT | tak | `CONTEST_ID` | Wartość domyślna dla powiązanych QSO. |
