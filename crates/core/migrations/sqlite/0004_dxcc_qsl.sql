-- Schemat logu, wersja 4 (SQLite): kraj DXCC korespondenta i otrzymane potwierdzenia.
-- Kontrakt z innymi projektami: docs/schema.md. Uzasadnienie: zmiana add-dxcc, design.md D3.

-- Nazwy kolumn jak pola ADIF; NULL = brak.
-- Kraj DXCC według numeru ADIF (np. 230 = Niemcy), nazwa z listy krajów w chwili zapisu.
ALTER TABLE qso ADD COLUMN dxcc INTEGER;
ALTER TABLE qso ADD COLUMN country TEXT;
-- Kontynent: AF, AN, AS, EU, NA, OC, SA.
ALTER TABLE qso ADD COLUMN cont TEXT;
ALTER TABLE qso ADD COLUMN cqz INTEGER;
ALTER TABLE qso ADD COLUMN ituz INTEGER;
-- Potwierdzenia otrzymane: 'Y' albo NULL (= 'N'), data otrzymania YYYYMMDD.
ALTER TABLE qso ADD COLUMN lotw_qsl_rcvd TEXT;
ALTER TABLE qso ADD COLUMN lotw_qslrdate TEXT;
ALTER TABLE qso ADD COLUMN eqsl_qsl_rcvd TEXT;
ALTER TABLE qso ADD COLUMN eqsl_qslrdate TEXT;
-- Karta QSL.
ALTER TABLE qso ADD COLUMN qsl_rcvd TEXT;
ALTER TABLE qso ADD COLUMN qslrdate TEXT;

-- Zestawienia DXCC (kraj na paśmie, strefa) i dopasowanie potwierdzeń po znaku.
CREATE INDEX qso_dxcc_band ON qso (dxcc, band);
CREATE INDEX qso_cqz ON qso (cqz);

-- Widok odtworzony z nowymi kolumnami.
DROP VIEW qso_effective;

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
    q.grid,
    q.sota_ref,
    q.pota_ref,
    q.wwff_ref,
    q.iota,
    q.dxcc,
    q.country,
    q.cont,
    q.cqz,
    q.ituz,
    q.lotw_qsl_rcvd,
    q.lotw_qslrdate,
    q.eqsl_qsl_rcvd,
    q.eqsl_qslrdate,
    q.qsl_rcvd,
    q.qslrdate,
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
