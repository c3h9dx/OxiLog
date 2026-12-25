-- Schemat logu, wersja 8 (PostgreSQL): te same tabele, kolumny i ograniczenia co w SQLite
-- (add-postgres-backend D3; pilnuje tego test zgodności w schema_tests.rs).
-- Kontrakt z innymi projektami: docs/schema.md. Konwencje typów: design.md, D4.
-- Pola stacji muszą odpowiadać liście w crates/core/src/station_fields.rs
-- (pilnują tego testy zgodności).

-- Numer wersji schematu. Ustawia go mechanizm migracji, nie ta migracja.
CREATE TABLE schema_meta (
    id      INTEGER PRIMARY KEY CHECK (id = 1),
    version INTEGER NOT NULL
);

-- Metadane logu: jeden wiersz, zapisywany przy tworzeniu logu.
CREATE TABLE log_meta (
    id         INTEGER PRIMARY KEY CHECK (id = 1),
    log_id     UUID NOT NULL,
    backend    TEXT NOT NULL CHECK (backend IN ('sqlite', 'postgres')),
    created_at TIMESTAMPTZ NOT NULL
);

-- Backend logu jest stały (log-storage: „Backend logu jest stały”).
CREATE FUNCTION log_meta_backend_readonly() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.backend IS DISTINCT FROM OLD.backend THEN
        RAISE EXCEPTION 'backend logu nie może zostać zmieniony';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER log_meta_backend_readonly
BEFORE UPDATE ON log_meta
FOR EACH ROW EXECUTE FUNCTION log_meta_backend_readonly();

-- Profil QSO: konfiguracja i lokalizacja stacji.
CREATE TABLE qso_profile (
    id     UUID PRIMARY KEY,
    name   TEXT NOT NULL CHECK (name <> ''),
    locked BOOLEAN NOT NULL DEFAULT FALSE,

    station_call  TEXT NOT NULL CHECK (station_call <> ''),
    contest_id    TEXT,
    my_grid       TEXT,
    my_vucc_grids TEXT,
    my_city       TEXT,
    my_dxcc       INTEGER CHECK (my_dxcc BETWEEN 0 AND 999),
    my_cq_zone    INTEGER CHECK (my_cq_zone BETWEEN 1 AND 40),
    my_itu_zone   INTEGER CHECK (my_itu_zone BETWEEN 1 AND 90),
    my_state      TEXT,
    my_cnty       TEXT,
    my_sota_ref   TEXT,
    my_pota_ref   TEXT,
    my_wwff_ref   TEXT,
    my_iota       TEXT,
    my_sig        TEXT,
    my_sig_info   TEXT
);

-- QSO. Pola stacji to nadpisania: NULL oznacza „dziedzicz z profilu” (design.md, D5).
-- Nazwy kolumn jak pola ADIF; NULL = brak, o ile opis kolumny nie mówi inaczej.
-- Widok qso_effective ma te same kolumny w tej samej kolejności (pilnują tego testy zgodności).
CREATE TABLE qso (
    id         UUID PRIMARY KEY,
    profile_id UUID REFERENCES qso_profile (id) ON DELETE RESTRICT,

    -- Łączność. Częstotliwości w Hz, moc nadawania w watach (pole QSO, nie profilu).
    call      TEXT NOT NULL CHECK (call <> ''),
    qso_time  TIMESTAMPTZ NOT NULL,
    -- Pasma i propagacja ze słowników ADIF 3.1.8, takich samych jak w crates/core/src/band.rs.
    band      TEXT CHECK (band IN (
        '2190M', '630M', '560M', '160M', '80M', '60M', '40M', '30M', '20M', '17M', '15M',
        '12M', '10M', '8M', '6M', '5M', '4M', '2M', '1.25M', '70CM', '33CM', '23CM',
        '13CM', '9CM', '6CM', '3CM', '1.25CM', '6MM', '4MM', '2.5MM', '2MM', '1MM', 'SUBMM'
    )),
    freq_hz   BIGINT CHECK (freq_hz > 0),
    band_rx   TEXT CHECK (band_rx IN (
        '2190M', '630M', '560M', '160M', '80M', '60M', '40M', '30M', '20M', '17M', '15M',
        '12M', '10M', '8M', '6M', '5M', '4M', '2M', '1.25M', '70CM', '33CM', '23CM',
        '13CM', '9CM', '6CM', '3CM', '1.25CM', '6MM', '4MM', '2.5MM', '2MM', '1MM', 'SUBMM'
    )),
    freq_rx   BIGINT CHECK (freq_rx > 0),
    mode      TEXT NOT NULL CHECK (mode <> ''),
    rst_sent  TEXT,
    rst_rcvd  TEXT,
    tx_pwr    DOUBLE PRECISION CHECK (tx_pwr >= 0),
    prop_mode TEXT CHECK (prop_mode IN (
        'AS', 'AUE', 'AUR', 'BS', 'ECH', 'EME', 'ES', 'F2', 'FAI', 'GWAVE', 'INTERNET',
        'ION', 'IRL', 'LOS', 'MS', 'RPT', 'RS', 'SAT', 'TEP', 'TR'
    )),
    sat_name  TEXT,

    -- Zawody: identyfikator (pole stacji, dziedziczone z profilu) i wymiana.
    contest_id TEXT,
    stx        BIGINT CHECK (stx >= 0),
    stx_string TEXT,
    srx        BIGINT CHECK (srx >= 0),
    srx_string TEXT,

    -- Korespondent. Lokatory Maidenhead wielkimi literami; vucc_grids to lokatory graniczne.
    name       TEXT,
    qth        TEXT,
    grid       TEXT,
    vucc_grids TEXT,
    state      TEXT,
    -- Hrabstwo, np. CT,HARTFORD.
    cnty       TEXT,
    -- Kraj DXCC według numeru ADIF (np. 230 = Niemcy), z listy krajów w chwili zapisu.
    dxcc       INTEGER CHECK (dxcc BETWEEN 0 AND 999),
    cont       TEXT CHECK (cont IN ('AF', 'AN', 'AS', 'EU', 'NA', 'OC', 'SA')),
    cqz        INTEGER CHECK (cqz BETWEEN 1 AND 40),
    ituz       INTEGER CHECK (ituz BETWEEN 1 AND 90),

    -- Referencje korespondenta, wielkimi literami: SOTA np. OK/KR-001; POTA np. SP-0001, kilka
    -- po przecinku (QSO na styku parków); WWFF np. SPFF-0001; IOTA np. EU-024.
    sota_ref TEXT,
    pota_ref TEXT,
    wwff_ref TEXT,
    iota     TEXT,

    -- Notatka: komentarz do QSO, jeden wiersz (add-sota-csv-export).
    comment TEXT,

    -- Pogoda kosmiczna w chwili QSO (add-qso-space-weather).
    sfi     INTEGER CHECK (sfi BETWEEN 0 AND 300),
    k_index INTEGER CHECK (k_index BETWEEN 0 AND 9),
    a_index INTEGER CHECK (a_index BETWEEN 0 AND 400),

    -- Karta QSL (add-qsl-card-sending D1). Stany zawsze mają literę, 'N' = niewysłana albo
    -- nieotrzymana, jak brak pola w ADIF; daty YYYYMMDD tylko przy 'Y'; qsl_via to manager.
    qsl_sent     TEXT NOT NULL DEFAULT 'N' CHECK (qsl_sent IN ('Y', 'N', 'R', 'Q', 'I')),
    qslsdate     TEXT,
    qsl_sent_via TEXT CHECK (qsl_sent_via IN ('B', 'D', 'E')),
    qsl_via      TEXT,
    qsl_rcvd     TEXT NOT NULL DEFAULT 'N' CHECK (qsl_rcvd IN ('Y', 'N', 'R', 'I')),
    qslrdate     TEXT,

    -- Serwisy (add-online-services D5, constrain-adif-columns D1). LoTW i eQSL zawsze mają
    -- literę: 'N' = „do wysłania” albo nieotrzymane. W Club Log 'N' znaczy „nie wysyłać”,
    -- a „do wysłania” to NULL. Daty YYYYMMDD, odbioru tylko przy 'Y'.
    -- LoTW
    lotw_qsl_sent TEXT NOT NULL DEFAULT 'N' CHECK (lotw_qsl_sent IN ('Y', 'N', 'R', 'Q', 'I')),
    lotw_qslsdate TEXT,
    lotw_qsl_rcvd TEXT NOT NULL DEFAULT 'N' CHECK (lotw_qsl_rcvd IN ('Y', 'N', 'R', 'I')),
    lotw_qslrdate TEXT,
    -- eQSL
    eqsl_qsl_sent TEXT NOT NULL DEFAULT 'N' CHECK (eqsl_qsl_sent IN ('Y', 'N', 'R', 'Q', 'I')),
    eqsl_qslsdate TEXT,
    eqsl_qsl_rcvd TEXT NOT NULL DEFAULT 'N' CHECK (eqsl_qsl_rcvd IN ('Y', 'N', 'R', 'I')),
    eqsl_qslrdate TEXT,
    -- Club Log
    clublog_qso_upload_status TEXT CHECK (clublog_qso_upload_status IN ('Y', 'N', 'M')),
    clublog_qso_upload_date   TEXT,

    -- Własna stacja.
    operator      TEXT,
    station_call  TEXT,
    my_grid       TEXT,
    my_vucc_grids TEXT,
    my_city       TEXT,
    my_dxcc       INTEGER CHECK (my_dxcc BETWEEN 0 AND 999),
    my_cq_zone    INTEGER CHECK (my_cq_zone BETWEEN 1 AND 40),
    my_itu_zone   INTEGER CHECK (my_itu_zone BETWEEN 1 AND 90),
    my_state      TEXT,
    my_cnty       TEXT,
    my_sota_ref   TEXT,
    my_pota_ref   TEXT,
    my_wwff_ref   TEXT,
    my_iota       TEXT,
    my_sig        TEXT,
    my_sig_info   TEXT,

    -- Pola ADIF bez kolumny w QSO (add-adif-exchange D3): fragment ADIF `<NAME:4>Hans <QTH:6>Berlin`
    -- bez typów, w kolejności z pliku. Program ich nie edytuje.
    adif_extra TEXT,

    CHECK (freq_hz IS NOT NULL OR band IS NOT NULL)
);

CREATE INDEX qso_profile_id ON qso (profile_id);
CREATE INDEX qso_time ON qso (qso_time);
CREATE INDEX qso_call ON qso (call);
-- Zestawienia DXCC (kraj na paśmie, strefa) i dopasowanie potwierdzeń po znaku.
CREATE INDEX qso_dxcc_band ON qso (dxcc, band);
CREATE INDEX qso_cqz ON qso (cqz);
CREATE INDEX qso_call_band_profile ON qso (call, band, profile_id);
CREATE INDEX qso_profile_call ON qso (profile_id, call);

-- Znani operatorzy logu (operator-session).
CREATE TABLE operator (
    call TEXT PRIMARY KEY CHECK (call <> '')
);

-- Chwila ostatniego udanego pobrania potwierdzeń z serwisu (add-online-services D8):
-- klucz serwisu i data `YYYYMMDD` (UTC). Brak wiersza = jeszcze nie pobierano.
CREATE TABLE service_sync (
    service       TEXT PRIMARY KEY CHECK (service <> ''),
    last_download TEXT NOT NULL
);

-- Wartości efektywne QSO: zalecany sposób odczytu QSO przez inne projekty.
CREATE VIEW qso_effective AS
SELECT
    q.id,
    q.profile_id,
    q.call,
    q.qso_time,
    q.band,
    q.freq_hz,
    q.band_rx,
    q.freq_rx,
    q.mode,
    q.rst_sent,
    q.rst_rcvd,
    q.tx_pwr,
    q.prop_mode,
    q.sat_name,
    COALESCE(q.contest_id, p.contest_id) AS contest_id,
    q.stx,
    q.stx_string,
    q.srx,
    q.srx_string,
    q.name,
    q.qth,
    q.grid,
    q.vucc_grids,
    q.state,
    q.cnty,
    q.dxcc,
    q.cont,
    q.cqz,
    q.ituz,
    q.sota_ref,
    q.pota_ref,
    q.wwff_ref,
    q.iota,
    q.comment,
    q.sfi,
    q.k_index,
    q.a_index,
    q.qsl_sent,
    q.qslsdate,
    q.qsl_sent_via,
    q.qsl_via,
    q.qsl_rcvd,
    q.qslrdate,
    q.lotw_qsl_sent,
    q.lotw_qslsdate,
    q.lotw_qsl_rcvd,
    q.lotw_qslrdate,
    q.eqsl_qsl_sent,
    q.eqsl_qslsdate,
    q.eqsl_qsl_rcvd,
    q.eqsl_qslrdate,
    q.clublog_qso_upload_status,
    q.clublog_qso_upload_date,
    q.operator,
    COALESCE(q.station_call, p.station_call) AS station_call,
    COALESCE(q.my_grid, p.my_grid) AS my_grid,
    COALESCE(q.my_vucc_grids, p.my_vucc_grids) AS my_vucc_grids,
    COALESCE(q.my_city, p.my_city) AS my_city,
    COALESCE(q.my_dxcc, p.my_dxcc) AS my_dxcc,
    COALESCE(q.my_cq_zone, p.my_cq_zone) AS my_cq_zone,
    COALESCE(q.my_itu_zone, p.my_itu_zone) AS my_itu_zone,
    COALESCE(q.my_state, p.my_state) AS my_state,
    COALESCE(q.my_cnty, p.my_cnty) AS my_cnty,
    COALESCE(q.my_sota_ref, p.my_sota_ref) AS my_sota_ref,
    COALESCE(q.my_pota_ref, p.my_pota_ref) AS my_pota_ref,
    COALESCE(q.my_wwff_ref, p.my_wwff_ref) AS my_wwff_ref,
    COALESCE(q.my_iota, p.my_iota) AS my_iota,
    COALESCE(q.my_sig, p.my_sig) AS my_sig,
    COALESCE(q.my_sig_info, p.my_sig_info) AS my_sig_info,
    q.adif_extra
FROM qso AS q
LEFT JOIN qso_profile AS p ON p.id = q.profile_id;

-- Powiadomienia o zmianach (add-postgres-sync D1), tylko w PostgreSQL. Każde polecenie SQL, które
-- zmienia QSO, profile albo operatorów, wysyła na kanał `oxilog_log` jeden JSON: schemat, tabela,
-- rodzaj zmiany, `client` (parametr sesji `oxilog.client`) i do 50 identyfikatorów w `ids`; przy
-- większej liczbie zamiast nich `"reload": true`. Z `oxilog.bulk = 'on'` trigger milczy.
CREATE FUNCTION oxilog_notify() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
    n BIGINT;
    keys JSON;
    message JSONB;
BEGIN
    IF coalesce(current_setting('oxilog.bulk', true), '') = 'on' THEN
        RETURN NULL;
    END IF;
    SELECT count(*) INTO n FROM changed;
    IF n = 0 THEN
        RETURN NULL;
    END IF;
    message := jsonb_build_object('schema', TG_TABLE_SCHEMA, 'table', TG_TABLE_NAME, 'op', lower(TG_OP),
        'client', coalesce(current_setting('oxilog.client', true), ''));
    IF n > 50 THEN
        message := message || '{"reload": true}';
    ELSIF TG_TABLE_NAME <> 'operator' THEN
        SELECT json_agg(id) INTO keys FROM changed;
        message := message || jsonb_build_object('ids', keys);
    END IF;
    PERFORM pg_notify('oxilog_log', message::text);
    RETURN NULL;
END;
$$;

CREATE TRIGGER qso_notify_insert AFTER INSERT ON qso REFERENCING NEW TABLE AS changed
FOR EACH STATEMENT EXECUTE FUNCTION oxilog_notify();
CREATE TRIGGER qso_notify_update AFTER UPDATE ON qso REFERENCING NEW TABLE AS changed
FOR EACH STATEMENT EXECUTE FUNCTION oxilog_notify();
CREATE TRIGGER qso_notify_delete AFTER DELETE ON qso REFERENCING OLD TABLE AS changed
FOR EACH STATEMENT EXECUTE FUNCTION oxilog_notify();
CREATE TRIGGER qso_profile_notify_insert AFTER INSERT ON qso_profile REFERENCING NEW TABLE AS changed
FOR EACH STATEMENT EXECUTE FUNCTION oxilog_notify();
CREATE TRIGGER qso_profile_notify_update AFTER UPDATE ON qso_profile REFERENCING NEW TABLE AS changed
FOR EACH STATEMENT EXECUTE FUNCTION oxilog_notify();
CREATE TRIGGER qso_profile_notify_delete AFTER DELETE ON qso_profile REFERENCING OLD TABLE AS changed
FOR EACH STATEMENT EXECUTE FUNCTION oxilog_notify();
CREATE TRIGGER operator_notify_insert AFTER INSERT ON operator REFERENCING NEW TABLE AS changed
FOR EACH STATEMENT EXECUTE FUNCTION oxilog_notify();
CREATE TRIGGER operator_notify_update AFTER UPDATE ON operator REFERENCING NEW TABLE AS changed
FOR EACH STATEMENT EXECUTE FUNCTION oxilog_notify();
CREATE TRIGGER operator_notify_delete AFTER DELETE ON operator REFERENCING OLD TABLE AS changed
FOR EACH STATEMENT EXECUTE FUNCTION oxilog_notify();
