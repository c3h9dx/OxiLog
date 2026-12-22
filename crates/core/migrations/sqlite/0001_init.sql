-- Schemat logu, wersja 1 (SQLite).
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
    log_id     TEXT NOT NULL,
    backend    TEXT NOT NULL CHECK (backend IN ('sqlite', 'postgres')),
    created_at TEXT NOT NULL
);

-- Backend logu jest stały (log-storage: „Backend logu jest stały”).
CREATE TRIGGER log_meta_backend_readonly
BEFORE UPDATE OF backend ON log_meta
BEGIN
    SELECT RAISE(ABORT, 'backend logu nie może zostać zmieniony');
END;

-- Profil QSO: konfiguracja i lokalizacja stacji.
CREATE TABLE qso_profile (
    id     TEXT PRIMARY KEY,
    name   TEXT NOT NULL CHECK (name <> ''),
    locked INTEGER NOT NULL DEFAULT 0 CHECK (locked IN (0, 1)),
    station_call TEXT NOT NULL CHECK (station_call <> ''),
    my_grid      TEXT,
    my_vucc_grids TEXT,
    my_city      TEXT,
    my_dxcc      INTEGER,
    my_cq_zone   INTEGER,
    my_itu_zone  INTEGER,
    my_state     TEXT,
    my_cnty      TEXT,
    my_lat       REAL,
    my_lon       REAL,
    my_altitude  REAL,
    my_sota_ref  TEXT,
    my_pota_ref  TEXT,
    my_wwff_ref  TEXT,
    my_iota      TEXT,
    my_sig       TEXT,
    my_sig_info  TEXT,
    my_rig       TEXT,
    my_antenna   TEXT,
    tx_pwr       REAL
);

-- QSO. Pola stacji to nadpisania: NULL oznacza „dziedzicz z profilu” (design.md, D5).
CREATE TABLE qso (
    id         TEXT PRIMARY KEY,
    profile_id TEXT REFERENCES qso_profile (id) ON DELETE RESTRICT,
    call       TEXT NOT NULL CHECK (call <> ''),
    qso_time   TEXT NOT NULL,
    freq_hz    INTEGER CHECK (freq_hz > 0),
    band       TEXT,
    mode       TEXT NOT NULL CHECK (mode <> ''),
    rst_sent   TEXT,
    rst_rcvd   TEXT,
    operator   TEXT,
    -- Imię i QTH korespondenta (ADIF NAME, QTH; add-callbook-lookup D1). NULL = brak.
    name       TEXT,
    qth        TEXT,
    -- Komentarz do QSO (ADIF COMMENT, jeden wiersz; add-sota-csv-export). NULL = brak.
    comment    TEXT,
    -- Pogoda kosmiczna w chwili QSO (ADIF SFI, K_INDEX, A_INDEX; add-qso-space-weather). NULL = brak.
    sfi        INTEGER CHECK (sfi BETWEEN 0 AND 300),
    k_index    INTEGER CHECK (k_index BETWEEN 0 AND 9),
    a_index    INTEGER CHECK (a_index BETWEEN 0 AND 400),
    -- Propagacja, satelita, odbiór i lokatory graniczne korespondenta (ADIF PROP_MODE, SAT_NAME, BAND_RX, FREQ_RX
    -- w Hz, VUCC_GRIDS; add-vucc-award). NULL = brak.
    prop_mode     TEXT,
    sat_name      TEXT,
    band_rx       TEXT,
    freq_rx       INTEGER CHECK (freq_rx > 0),
    vucc_grids    TEXT,
    -- Stany wysłania do serwisów (add-online-services D5): surowa litera ADIF i data YYYYMMDD;
    -- NULL = brak pola („do wysłania”). Bez migracji: przed wydaniem 1.0.0 schemat zmienia się w miejscu.
    lotw_qsl_sent             TEXT,
    lotw_qslsdate             TEXT,
    eqsl_qsl_sent             TEXT,
    eqsl_qslsdate             TEXT,
    clublog_qso_upload_status TEXT,
    clublog_qso_upload_date   TEXT,
    station_call TEXT,
    my_grid      TEXT,
    my_vucc_grids TEXT,
    my_city      TEXT,
    my_dxcc      INTEGER,
    my_cq_zone   INTEGER,
    my_itu_zone  INTEGER,
    my_state     TEXT,
    my_cnty      TEXT,
    my_lat       REAL,
    my_lon       REAL,
    my_altitude  REAL,
    my_sota_ref  TEXT,
    my_pota_ref  TEXT,
    my_wwff_ref  TEXT,
    my_iota      TEXT,
    my_sig       TEXT,
    my_sig_info  TEXT,
    my_rig       TEXT,
    my_antenna   TEXT,
    tx_pwr       REAL,
    CHECK (freq_hz IS NOT NULL OR band IS NOT NULL)
);

CREATE INDEX qso_profile_id ON qso (profile_id);
CREATE INDEX qso_time ON qso (qso_time);
CREATE INDEX qso_call ON qso (call);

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
    q.freq_hz,
    q.band,
    q.mode,
    q.rst_sent,
    q.rst_rcvd,
    q.operator,
    COALESCE(q.station_call, p.station_call) AS station_call,
    COALESCE(q.my_grid, p.my_grid) AS my_grid,
    COALESCE(q.my_city, p.my_city) AS my_city,
    COALESCE(q.my_dxcc, p.my_dxcc) AS my_dxcc,
    COALESCE(q.my_cq_zone, p.my_cq_zone) AS my_cq_zone,
    COALESCE(q.my_itu_zone, p.my_itu_zone) AS my_itu_zone,
    COALESCE(q.my_state, p.my_state) AS my_state,
    COALESCE(q.my_cnty, p.my_cnty) AS my_cnty,
    COALESCE(q.my_lat, p.my_lat) AS my_lat,
    COALESCE(q.my_lon, p.my_lon) AS my_lon,
    COALESCE(q.my_altitude, p.my_altitude) AS my_altitude,
    COALESCE(q.my_sota_ref, p.my_sota_ref) AS my_sota_ref,
    COALESCE(q.my_pota_ref, p.my_pota_ref) AS my_pota_ref,
    COALESCE(q.my_wwff_ref, p.my_wwff_ref) AS my_wwff_ref,
    COALESCE(q.my_iota, p.my_iota) AS my_iota,
    COALESCE(q.my_sig, p.my_sig) AS my_sig,
    COALESCE(q.my_sig_info, p.my_sig_info) AS my_sig_info,
    COALESCE(q.my_rig, p.my_rig) AS my_rig,
    COALESCE(q.my_antenna, p.my_antenna) AS my_antenna,
    COALESCE(q.tx_pwr, p.tx_pwr) AS tx_pwr
FROM qso AS q
LEFT JOIN qso_profile AS p ON p.id = q.profile_id;
