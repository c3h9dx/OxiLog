ALTER TABLE qso_profile ADD COLUMN contest_id TEXT;

-- Przenieś identyfikator tylko w profilach, w których każde QSO ma tę samą
-- wartość. Profile mieszane zachowują dotychczasowe wartości w poszczególnych QSO.
UPDATE qso_profile AS p
SET contest_id = source.contest_id
FROM (
    SELECT profile_id, MIN(contest_id) AS contest_id
    FROM qso
    WHERE profile_id IS NOT NULL
    GROUP BY profile_id
    HAVING COUNT(*) = COUNT(contest_id)
       AND MIN(contest_id) = MAX(contest_id)
       AND TRIM(MIN(contest_id)) <> ''
) AS source
WHERE p.id = source.profile_id;

UPDATE qso AS q
SET contest_id = NULL
WHERE q.contest_id = (
    SELECT p.contest_id FROM qso_profile AS p WHERE p.id = q.profile_id
);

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
    q.stx_string,
    q.srx_string,
    q.stx,
    q.srx,
    q.state,
    COALESCE(q.contest_id, p.contest_id) AS contest_id,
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
