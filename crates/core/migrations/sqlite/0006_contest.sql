ALTER TABLE qso ADD COLUMN stx INTEGER CHECK (stx > 0);
ALTER TABLE qso ADD COLUMN srx INTEGER CHECK (srx > 0);
ALTER TABLE qso ADD COLUMN state TEXT;
-- Hrabstwo korespondenta (ADIF CNTY), np. CT,HARTFORD.
ALTER TABLE qso ADD COLUMN cnty TEXT;
ALTER TABLE qso ADD COLUMN contest_id TEXT;
CREATE INDEX qso_profile_call ON qso (profile_id, call);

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
    q.contest_id,
    q.operator,
    q.tx_pwr,
    q.grid,
    q.sota_ref,
    q.pota_ref,
    q.wwff_ref,
    q.iota,
    q.dxcc,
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
    COALESCE(q.my_sota_ref, p.my_sota_ref) AS my_sota_ref,
    COALESCE(q.my_pota_ref, p.my_pota_ref) AS my_pota_ref,
    COALESCE(q.my_wwff_ref, p.my_wwff_ref) AS my_wwff_ref,
    COALESCE(q.my_iota, p.my_iota) AS my_iota,
    COALESCE(q.my_sig, p.my_sig) AS my_sig,
    COALESCE(q.my_sig_info, p.my_sig_info) AS my_sig_info
FROM qso AS q
LEFT JOIN qso_profile AS p ON p.id = q.profile_id;
