//! Repozytoria na bazie SQLite.

use std::sync::atomic::{AtomicU64, Ordering};

use futures_util::TryStreamExt;
use sqlx::sqlite::{SqliteArguments, SqliteRow};
use sqlx::{AssertSqlSafe, Row, Sqlite, SqlitePool};
use uuid::Uuid;

use super::*;

impl Columns for SqliteRow {
    fn text(&self, column: &str) -> Result<Option<String>> {
        Ok(self.try_get(column)?)
    }

    fn int(&self, column: &str) -> Result<Option<i64>> {
        Ok(self.try_get(column)?)
    }

    fn real(&self, column: &str) -> Result<Option<f64>> {
        Ok(self.try_get(column)?)
    }
}

/// Repozytoria na bazie SQLite.
#[derive(Debug, Clone)]
pub struct SqliteStore {
    pool: SqlitePool,
}

type Q<'q> = sqlx::query::Query<'q, Sqlite, SqliteArguments>;

/// Dołącza wartości wszystkich pól stacji w kolejności z listy.
fn bind_station<'q>(mut q: Q<'q>, v: &StationValues) -> Q<'q> {
    for f in STATION_FIELDS {
        q = bind_value(q, f.ty, v.get(f.column).cloned());
    }
    q
}

fn bind_value<'q>(q: Q<'q>, ty: FieldType, v: Option<Value>) -> Q<'q> {
    match ty {
        FieldType::Text => q.bind(v.and_then(|v| v.as_text().map(str::to_owned))),
        FieldType::Integer => q.bind(v.and_then(|v| if let Value::Integer(i) = v { Some(i) } else { None })),
    }
}

/// Odczytuje profile i QSO na jednym połączeniu (add-log-sync-import D1). Wiersz z samej
/// tabeli `qso` ma w kolumnach stacji surowe nadpisania.
pub(super) async fn read_snapshot(conn: &mut sqlx::SqliteConnection) -> Result<LogSnapshot> {
    let rows = sqlx::query("SELECT * FROM qso_profile ORDER BY id").fetch_all(&mut *conn).await?;
    let profiles = rows.iter().map(read_profile).collect::<Result<_>>()?;
    let sql = format!("SELECT q.*, {} FROM qso AS q ORDER BY q.qso_time, q.id", override_flags());
    let mut qsos = Vec::new();
    let mut rows = sqlx::query(AssertSqlSafe(sql)).fetch(&mut *conn);
    while let Some(row) = rows.try_next().await? {
        qsos.push(record(read_qso(&row)?, row.try_get("adif_extra")?));
    }
    Ok(LogSnapshot { profiles, qsos })
}

/// Pola dodatkowe QSO bez pól `names`, w zapisie kolumny `adif_extra`.
async fn extra_without(tx: &mut sqlx::SqliteConnection, id: Uuid, names: &[&str]) -> Result<Option<String>> {
    let old: Option<String> = sqlx::query_scalar("SELECT adif_extra FROM qso WHERE id = ?").bind(id.to_string()).fetch_optional(tx).await?.flatten();
    let fields = old.as_deref().map(crate::adif::decode_fields).unwrap_or_default();
    let kept: Vec<crate::adif::Field> = fields.into_iter().filter(|f| !names.contains(&f.name.as_str())).collect();
    Ok(crate::adif::encode_fields(&kept))
}

/// Zapytanie wstawiające QSO ze wszystkimi kolumnami zapisu.
pub(super) fn profile_insert_query(p: &QsoProfile) -> Q<'_> {
    let sql = format!(
        "INSERT INTO qso_profile (id, name, locked, {}) VALUES (?, ?, ?{})",
        cols(""),
        ", ?".repeat(STATION_FIELDS.len())
    );
    let q = sqlx::query(AssertSqlSafe(sql)).bind(p.id.to_string()).bind(p.name.clone()).bind(i64::from(p.locked));
    bind_station(q, &p.station)
}

pub(super) fn insert_query(r: &QsoRecord) -> Q<'_> {
    let sql = format!(
        "INSERT INTO qso (id, profile_id, call, qso_time, freq_hz, band, mode, rst_sent, rst_rcvd, grid, name, qth, comment, tx_pwr, sfi, k_index, a_index,
             prop_mode, sat_name, band_rx, freq_rx, vucc_grids,
             sota_ref, pota_ref, wwff_ref, iota, dxcc, cont, cqz, ituz, stx_string, srx_string, stx, srx, state, cnty, operator,
             lotw_qsl_rcvd, lotw_qslrdate, eqsl_qsl_rcvd, eqsl_qslrdate, qsl_rcvd, qslrdate,
             lotw_qsl_sent, lotw_qslsdate, eqsl_qsl_sent, eqsl_qslsdate, clublog_qso_upload_status, clublog_qso_upload_date,
             qsl_sent, qslsdate, qsl_sent_via, qsl_via, adif_extra, {})
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?{})",
        cols(""),
        ", ?".repeat(STATION_FIELDS.len())
    );
    let q = sqlx::query(AssertSqlSafe(sql))
        .bind(r.id.to_string())
        .bind(r.profile_id.map(|p| p.to_string()))
        .bind(r.qso.call.clone())
        .bind(r.qso_time.clone())
        .bind(r.qso.freq_hz)
        .bind(r.qso.band.clone())
        .bind(r.qso.mode.clone())
        .bind(r.qso.rst_sent.clone())
        .bind(r.qso.rst_rcvd.clone())
        .bind(r.qso.grid.clone())
        .bind(r.qso.name.clone())
        .bind(r.qso.qth.clone())
        .bind(r.qso.comment.clone())
        .bind(r.qso.tx_pwr)
        .bind(r.qso.solar.sfi)
        .bind(r.qso.solar.k_index)
        .bind(r.qso.solar.a_index)
        .bind(r.qso.prop.prop_mode.clone())
        .bind(r.qso.prop.sat_name.clone())
        .bind(r.qso.prop.band_rx.clone())
        .bind(r.qso.prop.freq_rx)
        .bind(r.qso.prop.vucc_grids.clone())
        .bind(r.qso.refs.sota_ref.clone())
        .bind(r.qso.refs.pota_ref.clone())
        .bind(r.qso.refs.wwff_ref.clone())
        .bind(r.qso.refs.iota.clone())
        .bind(r.qso.dxcc.dxcc.map(i64::from))
        .bind(r.qso.dxcc.cont.clone())
        .bind(r.qso.dxcc.cqz.map(i64::from))
        .bind(r.qso.dxcc.ituz.map(i64::from))
        .bind(r.qso.stx_string.clone())
        .bind(r.qso.srx_string.clone())
        .bind(r.qso.stx)
        .bind(r.qso.srx)
        .bind(r.qso.state.clone())
        .bind(r.qso.cnty.clone())
        .bind(r.operator.clone())
        .bind(rcvd_code(&r.qsl.lotw))
        .bind(r.qsl.lotw.date.clone())
        .bind(rcvd_code(&r.qsl.eqsl))
        .bind(r.qsl.eqsl.date.clone())
        .bind(rcvd_code(&r.qsl.card))
        .bind(r.qsl.card.date.clone())
        .bind(sent_code(&r.upload, UploadService::Lotw))
        .bind(r.upload.lotw.date.clone())
        .bind(sent_code(&r.upload, UploadService::Eqsl))
        .bind(r.upload.eqsl.date.clone())
        .bind(sent_code(&r.upload, UploadService::ClubLog))
        .bind(r.upload.clublog.date.clone())
        .bind(r.card_sent.state.code().to_string())
        .bind(r.card_sent.date.clone())
        .bind(r.card_sent.via.map(|v| v.code().to_string()))
        .bind(r.card_sent.manager.clone())
        .bind(r.adif_extra.clone());
    bind_station(q, &r.qso.overrides)
}

/// Czy w logu jest QSO z tym samym znakiem, czasem, pasmem i emisją (add-wsjt-x-udp D6).
pub(super) async fn same_qso(conn: &mut sqlx::SqliteConnection, r: &QsoRecord) -> Result<bool> {
    let band = r.qso.band.as_deref().or_else(|| r.qso.freq_hz.and_then(crate::band::band_for_freq));
    let same: Option<i64> = sqlx::query_scalar(
        "SELECT 1 FROM qso WHERE upper(call) = upper(?) AND qso_time = ? AND upper(mode) = upper(?) AND upper(coalesce(band, '')) = upper(?) LIMIT 1",
    )
    .bind(&r.qso.call)
    .bind(&r.qso_time)
    .bind(&r.qso.mode)
    .bind(band.unwrap_or_default())
    .fetch_optional(conn)
    .await?;
    Ok(same.is_some())
}

impl SqliteStore {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    /// Lekkie wiersze podanych QSO, które są w logu.
    pub(super) async fn rows_of(&self, ids: &[Uuid]) -> Result<Vec<QsoRow>> {
        let mut out = Vec::new();
        let mut shared = SharedStations::new();
        for chunk in ids.chunks(500) {
            let marks = vec!["?"; chunk.len()].join(", ");
            let mut q = sqlx::query(AssertSqlSafe(row_select("", &format!("WHERE e.id IN ({marks}) ORDER BY e.qso_time, e.id"))));
            for id in chunk {
                q = q.bind(id.to_string());
            }
            for row in q.fetch_all(&self.pool).await? {
                out.push(read_row(&row, &mut shared)?);
            }
        }
        Ok(out)
    }
}

impl ProfileRepository for SqliteStore {
    async fn insert_profile(&self, p: &QsoProfile) -> Result<()> {
        profile_insert_query(p).execute(&self.pool).await?;
        Ok(())
    }

    async fn get_profile(&self, id: Uuid) -> Result<Option<QsoProfile>> {
        let row = sqlx::query("SELECT * FROM qso_profile WHERE id = ?")
            .bind(id.to_string())
            .fetch_optional(&self.pool)
            .await?;
        row.as_ref().map(read_profile).transpose()
    }

    async fn list_profiles(&self) -> Result<Vec<QsoProfile>> {
        let rows = sqlx::query("SELECT * FROM qso_profile ORDER BY name, id").fetch_all(&self.pool).await?;
        rows.iter().map(read_profile).collect()
    }

    async fn update_profile(&self, p: &QsoProfile, mark_clublog: bool) -> Result<Option<u64>> {
        let set = STATION_FIELDS.iter().map(|f| format!("{} = ?", f.column)).collect::<Vec<_>>().join(", ");
        let sql = format!("UPDATE qso_profile SET name = ?, {set} WHERE id = ? AND locked = 0");
        let mut tx = self.pool.begin().await?;
        let q = sqlx::query(AssertSqlSafe(sql)).bind(p.name.clone());
        let r = bind_station(q, &p.station).bind(p.id.to_string()).execute(&mut *tx).await?;
        if r.rows_affected() != 1 {
            return Ok(None);
        }
        let mut marked = 0;
        if mark_clublog {
            marked = sqlx::query(
                "UPDATE qso SET clublog_qso_upload_status = 'M' \
                 WHERE profile_id = ? AND station_call IS NULL AND UPPER(TRIM(clublog_qso_upload_status)) = 'Y'",
            )
            .bind(p.id.to_string())
            .execute(&mut *tx)
            .await?
            .rows_affected();
        }
        tx.commit().await?;
        Ok(Some(marked))
    }

    async fn set_profile_locked(&self, id: Uuid, locked: bool) -> Result<bool> {
        let r = sqlx::query("UPDATE qso_profile SET locked = ? WHERE id = ?")
            .bind(i64::from(locked))
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;
        Ok(r.rows_affected() == 1)
    }

    async fn count_profile_qsos(&self, id: Uuid) -> Result<u64> {
        let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM qso WHERE profile_id = ?")
            .bind(id.to_string())
            .fetch_one(&self.pool)
            .await?;
        Ok(n as u64)
    }

    async fn count_qsos_inheriting(&self, id: Uuid, columns: &[&'static str]) -> Result<u64> {
        if columns.is_empty() {
            return Ok(0);
        }
        // Nazwy kolumn pochodzą wyłącznie z listy pól stacji.
        debug_assert!(columns.iter().all(|c| crate::station_fields::by_column(c).is_some()));
        let any_null = columns.iter().map(|c| format!("{c} IS NULL")).collect::<Vec<_>>().join(" OR ");
        let sql = format!("SELECT COUNT(*) FROM qso WHERE profile_id = ? AND ({any_null})");
        let n: i64 = sqlx::query_scalar(AssertSqlSafe(sql)).bind(id.to_string()).fetch_one(&self.pool).await?;
        Ok(n as u64)
    }

    async fn count_qsos_with_overrides(&self, id: Uuid) -> Result<u64> {
        let any = STATION_FIELDS.iter().map(|f| format!("{} IS NOT NULL", f.column)).collect::<Vec<_>>().join(" OR ");
        let sql = format!("SELECT COUNT(*) FROM qso WHERE profile_id = ? AND ({any})");
        let n: i64 = sqlx::query_scalar(AssertSqlSafe(sql)).bind(id.to_string()).fetch_one(&self.pool).await?;
        Ok(n as u64)
    }

    async fn clear_overrides(&self, id: Uuid) -> Result<u64> {
        let set = STATION_FIELDS.iter().map(|f| format!("{} = NULL", f.column)).collect::<Vec<_>>().join(", ");
        let any = STATION_FIELDS.iter().map(|f| format!("{} IS NOT NULL", f.column)).collect::<Vec<_>>().join(" OR ");
        let sql = format!("UPDATE qso SET {set} WHERE profile_id = ? AND ({any})");
        let r = sqlx::query(AssertSqlSafe(sql)).bind(id.to_string()).execute(&self.pool).await?;
        Ok(r.rows_affected())
    }

    async fn delete_profile_with_qsos(&self, id: Uuid) -> Result<u64> {
        let mut tx = self.pool.begin().await?;
        let r = sqlx::query("DELETE FROM qso WHERE profile_id = ?").bind(id.to_string()).execute(&mut *tx).await?;
        sqlx::query("DELETE FROM qso_profile WHERE id = ?").bind(id.to_string()).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(r.rows_affected())
    }

    async fn delete_profile_keep_qsos(&self, id: Uuid) -> Result<u64> {
        let set = STATION_FIELDS
            .iter()
            .map(|f| format!("{0} = COALESCE({0}, (SELECT p.{0} FROM qso_profile AS p WHERE p.id = qso.profile_id))", f.column))
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!("UPDATE qso SET {set}, profile_id = NULL WHERE profile_id = ?");
        let mut tx = self.pool.begin().await?;
        let r = sqlx::query(AssertSqlSafe(sql)).bind(id.to_string()).execute(&mut *tx).await?;
        sqlx::query("DELETE FROM qso_profile WHERE id = ?").bind(id.to_string()).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(r.rows_affected())
    }
}

impl LogRepository for SqliteStore {
    /// Profile i QSO odczytane w jednej transakcji, więc równoczesny zapis nie rozdzieli QSO
    /// od jego profilu.
    async fn snapshot(&self) -> Result<LogSnapshot> {
        let mut tx = self.pool.begin().await?;
        let snapshot = read_snapshot(&mut tx).await?;
        tx.commit().await?;
        Ok(snapshot)
    }

    /// Plan i zapis importu w jednej transakcji z blokadą zapisu (add-log-sync-import D5);
    /// bez zgody i po błędzie transakcja jest wycofywana.
    async fn sync_import(&self, slave: &LogSnapshot, approved: &[ProfileQuestion]) -> Result<SyncOutcome> {
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let master = read_snapshot(&mut tx).await?;
        let plan = crate::sync::plan(&master, slave)?;
        if !crate::sync::is_approved(&plan.questions, approved) {
            return Ok(SyncOutcome::NeedsApproval(plan.questions));
        }
        for p in &plan.profiles {
            profile_insert_query(p).execute(&mut *tx).await?;
        }
        for r in &plan.qsos {
            insert_query(r).execute(&mut *tx).await?;
        }
        tx.commit().await?;
        Ok(SyncOutcome::Done(plan.report))
    }

    /// Przyjęcie profili na slave w jednej transakcji (add-log-sync-import D7).
    async fn receive_profiles(&self, sent: &[QsoProfile], approved: &[ProfileQuestion]) -> Result<ProfilesOutcome> {
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let rows = sqlx::query("SELECT * FROM qso_profile ORDER BY id").fetch_all(&mut *tx).await?;
        let present = rows.iter().map(read_profile).collect::<Result<Vec<_>>>()?;
        let plan = crate::sync::plan_profiles(&present, sent)?;
        if !crate::sync::is_approved(&plan.questions, approved) {
            return Ok(ProfilesOutcome::NeedsApproval(plan.questions));
        }
        for p in &plan.profiles {
            profile_insert_query(p).execute(&mut *tx).await?;
        }
        tx.commit().await?;
        Ok(ProfilesOutcome::Done { created: plan.profiles.len() as u64, already_present: plan.already_present })
    }

    /// QSO profilu do stanu zawodów z wartościami efektywnymi (nadpisania QSO albo profil),
    /// od najstarszego; o zaliczeniu do zawodów decyduje `contest_id` (add-contest-score-window).
    async fn contest_qsos(&self, profile: Uuid) -> Result<Vec<crate::contest::ContestQso>> {
        let mut rows = sqlx::query(
            "SELECT call, band, mode, dxcc, cont, cqz, ituz, stx, srx_string, contest_id,
                    station_call, my_dxcc, my_cq_zone, my_itu_zone
             FROM qso_effective WHERE profile_id = ? ORDER BY qso_time, id",
        )
        .bind(profile.to_string())
        .fetch(&self.pool);
        let mut qsos = Vec::new();
        while let Some(row) = rows.try_next().await? {
            qsos.push(read_contest(&row)?);
        }
        Ok(qsos)
    }

    /// Odczyt QSO do eksportu ADIF z polami dodatkowymi, od najstarszego: wszystkie albo podane
    /// (paczkami po 500, kolejność czasu w obrębie paczki). Każde QSO trafia do `f`.
    async fn export_rows(
        &self,
        ids: Option<&[Uuid]>,
        f: ExportRow<'_>,
    ) -> Result<()> {
        match ids {
            None => {
                let mut rows = sqlx::query(AssertSqlSafe(qso_select("ORDER BY e.qso_time, e.id"))).fetch(&self.pool);
                while let Some(row) = rows.try_next().await? {
                    let (q, extra) = read_with_extra(&row)?;
                    f(q, extra)?;
                }
            }
            Some(ids) => {
                for chunk in ids.chunks(500) {
                    let marks = vec!["?"; chunk.len()].join(", ");
                    let sql = qso_select(&format!("WHERE e.id IN ({marks}) ORDER BY e.qso_time, e.id"));
                    let mut q = sqlx::query(AssertSqlSafe(sql));
                    for id in chunk {
                        q = q.bind(id.to_string());
                    }
                    for row in q.fetch_all(&self.pool).await? {
                        let (q, extra) = read_with_extra(&row)?;
                        f(q, extra)?;
                    }
                }
            }
        }
        Ok(())
    }

    async fn qso_modes_for(&self, call: &str, band: &str, profile: Uuid) -> Result<Vec<String>> {
        Ok(sqlx::query_scalar("SELECT DISTINCT mode FROM qso WHERE call = ? AND band = ? AND profile_id = ?")
            .bind(call)
            .bind(band)
            .bind(profile.to_string())
            .fetch_all(&self.pool)
            .await?)
    }
}

impl QsoRepository for SqliteStore {
    async fn qsos_without_dxcc(&self) -> Result<Vec<(Uuid, String)>> {
        let rows: Vec<(String, String)> =
            sqlx::query_as("SELECT id, call FROM qso WHERE dxcc IS NULL ORDER BY qso_time, id").fetch_all(&self.pool).await?;
        rows.into_iter().map(|(id, call)| Ok((parse_id(&id)?, call))).collect()
    }

    async fn worked_summary(&self) -> Result<Vec<WorkedRow>> {
        // Częstotliwość tylko dla QSO bez pasma, żeby grupowanie nie rozbijało się na kHz.
        let sql = "SELECT dxcc, band, CASE WHEN band IS NULL THEN freq_hz END AS freq, mode, cqz,
                          UPPER(cont) AS cnt, NULLIF(UPPER(TRIM(state)), '') AS st,
                          sota_ref, pota_ref, wwff_ref, iota,
                          MAX(IFNULL(lotw_qsl_rcvd, '') = 'Y' OR IFNULL(qsl_rcvd, '') = 'Y') AS confirmed,
                          MAX(IFNULL(eqsl_qsl_rcvd, '') = 'Y') AS eqsl,
                          COUNT(*) AS qsos, MIN(qso_time) AS first,
                          COALESCE(q.station_call, p.station_call) AS own_call
                   FROM qso q LEFT JOIN qso_profile p ON p.id = q.profile_id
                   GROUP BY dxcc, band, freq, mode, cqz, cnt, st, sota_ref, pota_ref, wwff_ref, iota, own_call";
        let mut out = Vec::new();
        let mut rows = sqlx::query(sql).fetch(&self.pool);
        while let Some(row) = rows.try_next().await? {
            out.push(read_worked(&row)?);
        }
        Ok(out)
    }

    async fn vucc_rows(&self) -> Result<Vec<VuccRow>> {
        let sql = "SELECT id, qso_time, band, freq_hz, prop_mode, band_rx, freq_rx, grid, vucc_grids, my_grid, my_vucc_grids, profile_id, station_call,
                          (IFNULL(lotw_qsl_rcvd, '') = 'Y' OR IFNULL(qsl_rcvd, '') = 'Y') AS confirmed
                   FROM qso_effective";
        let mut out = Vec::new();
        let mut rows = sqlx::query(sql).fetch(&self.pool);
        while let Some(row) = rows.try_next().await? {
            out.push(read_vucc(&row)?);
        }
        Ok(out)
    }

    async fn qso_match_rows(&self, source: QslSource) -> Result<Vec<MatchRow>> {
        let rcvd = match source {
            QslSource::Lotw => "lotw_qsl_rcvd",
            QslSource::Eqsl => "eqsl_qsl_rcvd",
        };
        let sql = format!("SELECT id, call, qso_time, band, freq_hz, mode, dxcc, cqz, ituz, grid, state, cnty, iota,
                    prop_mode, sat_name, vucc_grids, band_rx, freq_rx, {rcvd} AS rcvd FROM qso");
        let mut out = Vec::new();
        let mut rows = sqlx::query(AssertSqlSafe(sql)).fetch(&self.pool);
        while let Some(row) = rows.try_next().await? {
            out.extend(read_match(&row)?);
        }
        Ok(out)
    }

    async fn set_confirmations(
        &self,
        source: QslSource,
        items: &[(Uuid, String)],
        details: &[DetailsUpdate],
        sync: Option<(&str, &str)>,
    ) -> Result<u64> {
        let sql = match source {
            QslSource::Lotw => "UPDATE qso SET lotw_qsl_rcvd = 'Y', lotw_qslrdate = ? WHERE id = ?",
            QslSource::Eqsl => "UPDATE qso SET eqsl_qsl_rcvd = 'Y', eqsl_qslrdate = ? WHERE id = ?",
        };
        let mut tx = self.pool.begin().await?;
        let mut n = 0;
        for (id, date) in items {
            n += sqlx::query(sql).bind(date).bind(id.to_string()).execute(&mut *tx).await?.rows_affected();
        }
        for d in details {
            sqlx::query(
                "UPDATE qso SET cont = CASE WHEN ?1 IS NULL THEN cont ELSE ?2 END, dxcc = COALESCE(?1, dxcc),
                     cqz = COALESCE(?3, cqz), ituz = COALESCE(?4, ituz), grid = COALESCE(?5, grid),
                     state = COALESCE(?6, state), cnty = COALESCE(?7, cnty), iota = COALESCE(?8, iota),
                     prop_mode = COALESCE(?9, prop_mode), sat_name = COALESCE(?10, sat_name), vucc_grids = COALESCE(?11, vucc_grids)
                 WHERE id = ?12",
            )
            .bind(d.set.dxcc.map(i64::from))
            .bind(&d.cont)
            .bind(d.set.cqz.map(i64::from))
            .bind(d.set.ituz.map(i64::from))
            .bind(&d.set.grid)
            .bind(&d.set.state)
            .bind(&d.set.cnty)
            .bind(&d.set.iota)
            .bind(&d.set.prop_mode)
            .bind(&d.set.sat_name)
            .bind(&d.set.vucc_grids)
            .bind(d.id.to_string())
            .execute(&mut *tx)
            .await?;
        }
        if let Some((service, at)) = sync {
            sqlx::query("INSERT INTO service_sync (service, last_download) VALUES (?, ?) ON CONFLICT (service) DO UPDATE SET last_download = excluded.last_download")
                .bind(service)
                .bind(at)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        Ok(n)
    }

    async fn pending_uploads(&self, service: UploadService) -> Result<Vec<Qso>> {
        let (code, _) = service.columns();
        // Litery bez stanu „wysłane” i „nie wysyłać” (SentState::view).
        let done = match service {
            UploadService::Lotw | UploadService::Eqsl => "'Y', 'I'",
            UploadService::ClubLog => "'Y', 'N'",
        };
        let sql = qso_select(&format!("WHERE e.{code} IS NULL OR UPPER(SUBSTR(TRIM(e.{code}), 1, 1)) NOT IN ({done}) ORDER BY e.qso_time, e.id"));
        let rows = sqlx::query(AssertSqlSafe(sql)).fetch_all(&self.pool).await?;
        rows.iter().map(read_qso).collect()
    }

    async fn mark_uploaded(&self, service: UploadService, ids: &[Uuid], date: &str) -> Result<u64> {
        let (code, date_col) = service.columns();
        let (status_field, date_field) = service.adif_fields();
        let sql = format!("UPDATE qso SET {code} = 'Y', {date_col} = ?, adif_extra = ? WHERE id = ?");
        let mut tx = self.pool.begin().await?;
        let mut n = 0;
        for id in ids {
            let kept = extra_without(&mut tx, *id, &[status_field, date_field]).await?;
            n += sqlx::query(AssertSqlSafe(sql.clone()))
                .bind(date)
                .bind(kept)
                .bind(id.to_string())
                .execute(&mut *tx)
                .await?
                .rows_affected();
        }
        tx.commit().await?;
        Ok(n)
    }

    async fn queued_cards(&self) -> Result<Vec<Qso>> {
        let sql = qso_select("WHERE e.qsl_sent = 'Q' ORDER BY e.qso_time, e.id");
        sqlx::query(AssertSqlSafe(sql)).fetch_all(&self.pool).await?.iter().map(read_qso).collect()
    }

    async fn mark_cards_sent(&self, ids: &[Uuid], date: &str) -> Result<u64> {
        let mut tx = self.pool.begin().await?;
        let mut n = 0;
        for id in ids {
            let kept = extra_without(&mut tx, *id, &["QSL_SENT", "QSLSDATE"]).await?;
            n += sqlx::query("UPDATE qso SET qsl_sent = 'Y', qslsdate = ?, adif_extra = ? WHERE id = ? AND qsl_sent = 'Q'")
                .bind(date)
                .bind(kept)
                .bind(id.to_string())
                .execute(&mut *tx)
                .await?
                .rows_affected();
        }
        tx.commit().await?;
        Ok(n)
    }

    async fn card_rows(&self, station: &str) -> Result<Vec<CardRow>> {
        let sql = format!("{CARD_ROWS}?");
        let rows = sqlx::query(AssertSqlSafe(sql)).bind(station.to_owned()).fetch_all(&self.pool).await?;
        Ok(rows.iter().map(read_card_row).collect::<Result<Vec<_>>>()?.into_iter().flatten().collect())
    }

    async fn queue_cards(&self, changes: &[CardChange]) -> Result<Vec<Uuid>> {
        let mut tx = self.pool.begin().await?;
        let mut changed = Vec::new();
        for c in changes {
            let kept = extra_without(&mut tx, c.id, c.adif_fields()).await?;
            let r = sqlx::query(
                "UPDATE qso SET qsl_sent = 'Q', qsl_sent_via = COALESCE(qsl_sent_via, 'B'), adif_extra = ?
                 WHERE id = ? AND (qsl_sent IN ('N', 'R') OR (qsl_sent = 'Q' AND qsl_sent_via IS NULL))",
            )
            .bind(kept)
            .bind(c.id.to_string())
            .execute(&mut *tx)
            .await?;
            if r.rows_affected() == 1 {
                changed.push(c.id);
            }
        }
        tx.commit().await?;
        Ok(changed)
    }

    async fn order_cards(&self, ids: &[Uuid]) -> Result<Vec<Uuid>> {
        let mut tx = self.pool.begin().await?;
        let mut changed = Vec::new();
        for id in ids {
            let kept = extra_without(&mut tx, *id, &["QSL_RCVD", "QSLRDATE"]).await?;
            let r = sqlx::query("UPDATE qso SET qsl_rcvd = 'R', adif_extra = ? WHERE id = ? AND qsl_rcvd = 'N'")
                .bind(kept)
                .bind(id.to_string())
                .execute(&mut *tx)
                .await?;
            if r.rows_affected() == 1 {
                changed.push(*id);
            }
        }
        tx.commit().await?;
        Ok(changed)
    }

    async fn last_download(&self, service: &str) -> Result<Option<String>> {
        Ok(sqlx::query_scalar("SELECT last_download FROM service_sync WHERE service = ?").bind(service).fetch_optional(&self.pool).await?)
    }

    async fn fill_dxcc(&self, batch: &[(Uuid, DxccFields)]) -> Result<u64> {
        let mut tx = self.pool.begin().await?;
        let mut n = 0;
        for (id, d) in batch {
            let r = sqlx::query("UPDATE qso SET dxcc = ?, cont = ?, cqz = ?, ituz = ? WHERE id = ? AND dxcc IS NULL")
                .bind(d.dxcc.map(i64::from))
                .bind(d.cont.clone())
                .bind(d.cqz.map(i64::from))
                .bind(d.ituz.map(i64::from))
                .bind(id.to_string())
                .execute(&mut *tx)
                .await?;
            n += r.rows_affected();
        }
        tx.commit().await?;
        Ok(n)
    }

    async fn insert_qso(&self, r: &QsoRecord) -> Result<()> {
        insert_query(r).execute(&self.pool).await?;
        Ok(())
    }

    async fn insert_qsos(&self, records: &[QsoRecord], progress: Option<&AtomicU64>) -> Result<u64> {
        let mut tx = self.pool.begin().await?;
        for (i, r) in records.iter().enumerate() {
            insert_query(r).execute(&mut *tx).await?;
            if let Some(p) = progress {
                p.store(i as u64 + 1, Ordering::Relaxed);
            }
        }
        tx.commit().await?;
        Ok(records.len() as u64)
    }

    async fn insert_import(&self, items: &[ImportItem], contests: &ContestNames, progress: Option<&AtomicU64>) -> Result<ImportWrite> {
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        // Profile czytane w transakcji: równoległy import czeka na blokadę i widzi profile
        // utworzone tutaj.
        let mut profiles: Vec<QsoProfile> = if items.iter().any(|i| i.auto) {
            let rows = sqlx::query("SELECT * FROM qso_profile ORDER BY id").fetch_all(&mut *tx).await?;
            rows.iter().map(read_profile).collect::<Result<_>>()?
        } else {
            Vec::new()
        };
        let mut out = ImportWrite::default();
        for (i, item) in items.iter().enumerate() {
            let known = profiles.len();
            let record = resolve_profile(item, &mut profiles, contests);
            for p in &profiles[known..] {
                profile_insert_query(p).execute(&mut *tx).await?;
                out.profiles_created += 1;
            }
            insert_query(&record).execute(&mut *tx).await?;
            out.imported += 1;
            if let Some(p) = progress {
                p.store(i as u64 + 1, Ordering::Relaxed);
            }
        }
        tx.commit().await?;
        Ok(out)
    }

    async fn insert_qso_if_new(&self, r: &QsoRecord) -> Result<bool> {
        // IMMEDIATE: blokada zapisu od początku, więc równoczesne zapisy tego samego QSO
        // sprawdzają duplikat po kolei.
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        if same_qso(&mut tx, r).await? {
            return Ok(false);
        }
        insert_query(r).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(true)
    }

    async fn adif_extra(&self, id: Uuid) -> Result<Option<String>> {
        Ok(sqlx::query_scalar("SELECT adif_extra FROM qso WHERE id = ?").bind(id.to_string()).fetch_optional(&self.pool).await?.flatten())
    }

    async fn dup_keys(&self) -> Result<Vec<DupKey>> {
        let mut out = Vec::new();
        let mut rows = sqlx::query("SELECT call, band, freq_hz, mode, qso_time FROM qso").fetch(&self.pool);
        while let Some(row) = rows.try_next().await? {
            out.push(read_dup_key(&row)?);
        }
        Ok(out)
    }

    async fn get_qso(&self, id: Uuid) -> Result<Option<Qso>> {
        let row = sqlx::query(AssertSqlSafe(qso_select("WHERE e.id = ?")))
            .bind(id.to_string())
            .fetch_optional(&self.pool)
            .await?;
        row.as_ref().map(read_qso).transpose()
    }

    async fn profile_qsos(&self, profile: Uuid) -> Result<Vec<Qso>> {
        let sql = qso_select("WHERE e.profile_id = ? ORDER BY e.qso_time, e.id");
        sqlx::query(AssertSqlSafe(sql)).bind(profile.to_string()).fetch_all(&self.pool).await?.iter().map(read_qso).collect()
    }

    async fn list_qsos(&self) -> Result<Vec<Qso>> {
        let rows = sqlx::query(AssertSqlSafe(qso_select("ORDER BY e.qso_time, e.id"))).fetch_all(&self.pool).await?;
        rows.iter().map(read_qso).collect()
    }

    async fn update_qso(&self, id: Uuid, e: &QsoEdit, upload: &UploadStatus, card_sent: &CardSent, adif_extra: Option<Option<String>>) -> Result<bool> {
        // Nowy profil: pola stacji tracą wyjątki i dziedziczą jego wartości.
        let profile = if e.profile_id.is_some() {
            let inherit: String = STATION_FIELDS.iter().map(|f| format!(", {} = NULL", f.column)).collect();
            format!("profile_id = ?{inherit}, ")
        } else {
            String::new()
        };
        let sql = format!(
            "UPDATE qso SET {profile}call = ?, qso_time = ?, freq_hz = ?, band = ?, mode = ?, rst_sent = ?, rst_rcvd = ?, grid = ?, name = ?, qth = ?, comment = ?, tx_pwr = ?, sfi = ?, k_index = ?, a_index = ?,
                 prop_mode = ?, sat_name = ?, band_rx = ?, freq_rx = ?, vucc_grids = ?,
                 sota_ref = ?, pota_ref = ?, wwff_ref = ?, iota = ?,
                 dxcc = ?, cont = ?, cqz = ?, ituz = ?, stx_string = ?, srx_string = ?, stx = ?, srx = ?, state = ?, cnty = ?,
                 lotw_qsl_rcvd = ?, lotw_qslrdate = ?, eqsl_qsl_rcvd = ?, eqsl_qslrdate = ?, qsl_rcvd = ?, qslrdate = ?,
                 lotw_qsl_sent = ?, lotw_qslsdate = ?, eqsl_qsl_sent = ?, eqsl_qslsdate = ?,
                 clublog_qso_upload_status = ?, clublog_qso_upload_date = ?,
                 qsl_sent = ?, qslsdate = ?, qsl_sent_via = ?, qsl_via = ?,
                 adif_extra = CASE WHEN ? THEN ? ELSE adif_extra END
             WHERE id = ?"
        );
        let mut q = sqlx::query(AssertSqlSafe(sql));
        if let Some(profile) = e.profile_id {
            q = q.bind(profile.to_string());
        }
        let r = q
        .bind(e.call.clone())
        .bind(e.qso_time.clone())
        .bind(e.freq_hz)
        .bind(e.band.clone())
        .bind(e.mode.clone())
        .bind(e.rst_sent.clone())
        .bind(e.rst_rcvd.clone())
        .bind(e.grid.clone())
        .bind(e.name.clone())
        .bind(e.qth.clone())
        .bind(e.comment.clone())
        .bind(e.tx_pwr)
        .bind(e.solar.sfi)
        .bind(e.solar.k_index)
        .bind(e.solar.a_index)
        .bind(e.prop_mode.clone())
        .bind(e.sat_name.clone())
        .bind(e.band_rx.clone())
        .bind(e.freq_rx)
        .bind(e.vucc_grids.clone())
        .bind(e.refs.sota_ref.clone())
        .bind(e.refs.pota_ref.clone())
        .bind(e.refs.wwff_ref.clone())
        .bind(e.refs.iota.clone())
        .bind(e.dxcc.dxcc.map(i64::from))
        .bind(e.dxcc.cont.clone())
        .bind(e.dxcc.cqz.map(i64::from))
        .bind(e.dxcc.ituz.map(i64::from))
        .bind(e.stx_string.as_deref())
        .bind(e.srx_string.as_deref())
        .bind(e.stx)
        .bind(e.srx)
        .bind(e.state.as_deref())
        .bind(e.cnty.as_deref())
        .bind(rcvd_code(&e.qsl.lotw))
        .bind(e.qsl.lotw.date.clone())
        .bind(rcvd_code(&e.qsl.eqsl))
        .bind(e.qsl.eqsl.date.clone())
        .bind(rcvd_code(&e.qsl.card))
        .bind(e.qsl.card.date.clone())
        .bind(sent_code(upload, UploadService::Lotw))
        .bind(upload.lotw.date.clone())
        .bind(sent_code(upload, UploadService::Eqsl))
        .bind(upload.eqsl.date.clone())
        .bind(sent_code(upload, UploadService::ClubLog))
        .bind(upload.clublog.date.clone())
        .bind(card_sent.state.code().to_string())
        .bind(card_sent.date.clone())
        .bind(card_sent.via.map(|v| v.code().to_string()))
        .bind(card_sent.manager.clone())
        .bind(adif_extra.is_some())
        .bind(adif_extra.flatten())
        .bind(id.to_string())
        .execute(&self.pool)
        .await?;
        Ok(r.rows_affected() == 1)
    }

    async fn delete_qso(&self, id: Uuid) -> Result<bool> {
        let result = sqlx::query("DELETE FROM qso WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected() == 1)
    }

    async fn list_qso_rows(&self) -> Result<Vec<QsoRow>> {
        // Strumieniowo: surowe wiersze bazy nie są trzymane w pamięci wszystkie naraz (D6).
        let mut out = Vec::new();
        let mut shared = SharedStations::new();
        let mut rows = sqlx::query(AssertSqlSafe(row_select("", "ORDER BY e.qso_time, e.id"))).fetch(&self.pool);
        while let Some(row) = rows.try_next().await? {
            out.push(read_row(&row, &mut shared)?);
        }
        out.shrink_to_fit();
        Ok(out)
    }

    async fn get_qso_row(&self, id: Uuid) -> Result<Option<QsoRow>> {
        let row = sqlx::query(AssertSqlSafe(row_select("", "WHERE e.id = ?")))
            .bind(id.to_string())
            .fetch_optional(&self.pool)
            .await?;
        row.as_ref().map(|row| read_row(row, &mut SharedStations::new())).transpose()
    }

    async fn set_qso_override(&self, id: Uuid, column: &'static str, value: Option<Value>) -> Result<bool> {
        let field = crate::station_fields::by_column(column).ok_or_else(|| Error::UnknownField(column.to_owned()))?;
        let sql = format!("UPDATE qso SET {} = ? WHERE id = ?", field.column);
        let q = bind_value(sqlx::query(AssertSqlSafe(sql)), field.ty, value);
        let r = q.bind(id.to_string()).execute(&self.pool).await?;
        Ok(r.rows_affected() == 1)
    }
}

impl OperatorRepository for SqliteStore {
    async fn add_operator(&self, call: &str) -> Result<()> {
        sqlx::query("INSERT INTO operator (call) VALUES (?) ON CONFLICT (call) DO NOTHING")
            .bind(call.to_owned())
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn list_operators(&self) -> Result<Vec<String>> {
        Ok(sqlx::query_scalar("SELECT call FROM operator ORDER BY call").fetch_all(&self.pool).await?)
    }
}
