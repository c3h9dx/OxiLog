-- Schemat logu, wersja 8 (SQLite): całość w jednym pliku (reorder-qso-columns D2).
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

    station_call  TEXT NOT NULL CHECK (station_call <> ''),
    contest_id    TEXT,
    my_grid       TEXT,
    my_vucc_grids TEXT,
    my_city       TEXT,
    my_dxcc       INTEGER,
    my_cq_zone    INTEGER,
    my_itu_zone   INTEGER,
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
    id         TEXT PRIMARY KEY,
    profile_id TEXT REFERENCES qso_profile (id) ON DELETE RESTRICT,

    -- Łączność. Częstotliwości w Hz, moc nadawania w watach (pole QSO, nie profilu).
    call      TEXT NOT NULL CHECK (call <> ''),
    qso_time  TEXT NOT NULL,
    band      TEXT,
    freq_hz   INTEGER CHECK (freq_hz > 0),
    band_rx   TEXT,
    freq_rx   INTEGER CHECK (freq_rx > 0),
    mode      TEXT NOT NULL CHECK (mode <> ''),
    rst_sent  TEXT,
    rst_rcvd  TEXT,
    tx_pwr    REAL CHECK (tx_pwr >= 0),
    prop_mode TEXT,
    sat_name  TEXT,

    -- Zawody: identyfikator (pole stacji, dziedziczone z profilu) i wymiana.
    contest_id TEXT,
    stx        INTEGER CHECK (stx > 0),
    stx_string TEXT,
    srx        INTEGER CHECK (srx > 0),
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
    dxcc       INTEGER,
    -- Kontynent: AF, AN, AS, EU, NA, OC, SA.
    cont       TEXT,
    cqz        INTEGER,
    ituz       INTEGER,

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

    -- Serwisy (add-online-services D5). Wysłanie: surowa litera ADIF, NULL = brak pola
    -- („do wysłania”). Odbiór: 'Y' albo NULL (= 'N'). Daty YYYYMMDD.
    -- LoTW
    lotw_qsl_sent TEXT,
    lotw_qslsdate TEXT,
    lotw_qsl_rcvd TEXT,
    lotw_qslrdate TEXT,
    -- eQSL
    eqsl_qsl_sent TEXT,
    eqsl_qslsdate TEXT,
    eqsl_qsl_rcvd TEXT,
    eqsl_qslrdate TEXT,
    -- Club Log
    clublog_qso_upload_status TEXT,
    clublog_qso_upload_date   TEXT,

    -- Własna stacja.
    operator      TEXT,
    station_call  TEXT,
    my_grid       TEXT,
    my_vucc_grids TEXT,
    my_city       TEXT,
    my_dxcc       INTEGER,
    my_cq_zone    INTEGER,
    my_itu_zone   INTEGER,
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
