//! Repozytoria na bazie PostgreSQL (add-postgres-backend D2, D5–D7).
//!
//! Każde działanie ma limit czasu. Po utracie połączenia albo przekroczeniu limitu cała pula
//! jest wymieniana, więc zawieszone połączenie nie wraca do użycia, a następne działanie
//! łączy się od nowa.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use futures_util::TryStreamExt;
use sqlx::postgres::{PgArguments, PgPoolOptions, PgRow};
use sqlx::{AssertSqlSafe, Decode, PgConnection, PgPool, Postgres, Row, TypeInfo, ValueRef};
use uuid::Uuid;

use super::*;
use crate::pg::{CONNECT_LIMIT, NO_ANSWER, PgConfig, STEP_LIMIT, classify};

/// Działanie na jednym rekordzie.
const SINGLE_LIMIT: Duration = Duration::from_secs(5);
/// Jedna z dwóch prób zapisu nowego QSO; z odczytem po zapisie najwyżej 10 s (D6).
const SAVE_LIMIT: Duration = Duration::from_millis(2500);
/// QSO w jednym `INSERT` importu; zapytanie PostgreSQL przyjmuje najwyżej 65 535 wartości.
const INSERT_ROWS: usize = 200;
/// Klucz blokady zapisu z ochroną przed powtórzonym komunikatem.
const IF_NEW_LOCK: i64 = 0x6f78_6966_6e65;

/// Zmiana stanu połączenia z serwerem, do Dziennika.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionEvent {
    /// Pierwszy błąd przerwy, z przyczyną.
    Lost(String),
    Restored,
}

#[derive(Debug)]
struct Inner {
    config: PgConfig,
    pool: Mutex<PgPool>,
    /// Trwająca przerwa i zdarzenia, których nikt jeszcze nie odebrał.
    status: Mutex<(bool, Vec<ConnectionEvent>)>,
}

/// Repozytoria na bazie PostgreSQL.
#[derive(Debug, Clone)]
pub struct PgStore {
    inner: Arc<Inner>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn new_pool(config: &PgConfig) -> PgPool {
    PgPoolOptions::new().max_connections(4).acquire_timeout(CONNECT_LIMIT).connect_lazy_with(config.options())
}

/// Jedno zapytanie działania na wielu rekordach, z limitem [`STEP_LIMIT`].
async fn step<T>(f: impl Future<Output = sqlx::Result<T>>) -> Result<T> {
    match tokio::time::timeout(STEP_LIMIT, f).await {
        Ok(r) => r.map_err(classify),
        Err(_) => Err(Error::ConnectionLost(NO_ANSWER.to_owned())),
    }
}

/// Wartość z typem kolumny.
#[derive(Clone)]
enum Bind {
    Text(Option<String>),
    Int(Option<i64>),
    Real(Option<f64>),
    Id(Option<Uuid>),
    /// Czas UTC `YYYY-MM-DDTHH:MM:SSZ`.
    Time(String),
    Bool(bool),
}

impl Bind {
    fn text(v: &Option<String>) -> Bind {
        Bind::Text(v.clone())
    }

    /// Znacznik wartości numer `n`; czas idzie jako tekst (D3).
    fn mark(&self, n: usize) -> String {
        if let Bind::Time(_) = self { format!("${n}::text::timestamptz") } else { format!("${n}") }
    }
}

type Q<'q> = sqlx::query::Query<'q, Postgres, PgArguments>;

fn bind(q: Q<'_>, v: Bind) -> Q<'_> {
    match v {
        // PostgreSQL nie przyjmuje znaku NUL w tekście.
        Bind::Text(v) => q.bind(v.map(|v| if v.contains('\0') { v.replace('\0', "") } else { v })),
        Bind::Int(v) => q.bind(v),
        Bind::Real(v) => q.bind(v),
        Bind::Id(v) => q.bind(v),
        Bind::Time(v) => q.bind(v),
        Bind::Bool(v) => q.bind(v),
    }
}

/// Kolumny z wartościami do zapisu.
type Values = Vec<(&'static str, Bind)>;

fn station_values(v: &StationValues) -> Values {
    STATION_FIELDS
        .iter()
        .map(|f| {
            let value = v.get(f.column);
            let bind = match f.ty {
                FieldType::Text => Bind::Text(value.and_then(|v| v.as_text().map(str::to_owned))),
                FieldType::Integer => Bind::Int(value.and_then(|v| if let Value::Integer(i) = v { Some(*i) } else { None })),
            };
            (f.column, bind)
        })
        .collect()
}

fn profile_values(p: &QsoProfile) -> Values {
    let mut v = vec![("id", Bind::Id(Some(p.id))), ("name", Bind::Text(Some(p.name.clone()))), ("locked", Bind::Bool(p.locked))];
    v.extend(station_values(&p.station));
    v
}

fn qsl_values(qsl: &Confirmations, upload: &UploadStatus, card: &CardSent) -> Values {
    vec![
        ("lotw_qsl_rcvd", Bind::Text(Some(rcvd_code(&qsl.lotw)))),
        ("lotw_qslrdate", Bind::text(&qsl.lotw.date)),
        ("eqsl_qsl_rcvd", Bind::Text(Some(rcvd_code(&qsl.eqsl)))),
        ("eqsl_qslrdate", Bind::text(&qsl.eqsl.date)),
        ("qsl_rcvd", Bind::Text(Some(rcvd_code(&qsl.card)))),
        ("qslrdate", Bind::text(&qsl.card.date)),
        ("lotw_qsl_sent", Bind::Text(sent_code(upload, UploadService::Lotw))),
        ("lotw_qslsdate", Bind::text(&upload.lotw.date)),
        ("eqsl_qsl_sent", Bind::Text(sent_code(upload, UploadService::Eqsl))),
        ("eqsl_qslsdate", Bind::text(&upload.eqsl.date)),
        ("clublog_qso_upload_status", Bind::Text(sent_code(upload, UploadService::ClubLog))),
        ("clublog_qso_upload_date", Bind::text(&upload.clublog.date)),
        ("qsl_sent", Bind::Text(Some(card.state.code().to_string()))),
        ("qslsdate", Bind::text(&card.date)),
        ("qsl_sent_via", Bind::Text(card.via.map(|v| v.code().to_string()))),
        ("qsl_via", Bind::text(&card.manager)),
    ]
}

fn refs_values(refs: &ContactedRefs, dxcc: &DxccFields) -> Values {
    vec![
        ("sota_ref", Bind::text(&refs.sota_ref)),
        ("pota_ref", Bind::text(&refs.pota_ref)),
        ("wwff_ref", Bind::text(&refs.wwff_ref)),
        ("iota", Bind::text(&refs.iota)),
        ("dxcc", Bind::Int(dxcc.dxcc.map(i64::from))),
        ("cont", Bind::text(&dxcc.cont)),
        ("cqz", Bind::Int(dxcc.cqz.map(i64::from))),
        ("ituz", Bind::Int(dxcc.ituz.map(i64::from))),
    ]
}

fn record_values(r: &QsoRecord) -> Values {
    let q = &r.qso;
    let mut v = vec![
        ("id", Bind::Id(Some(r.id))),
        ("profile_id", Bind::Id(r.profile_id)),
        ("call", Bind::Text(Some(q.call.clone()))),
        ("qso_time", Bind::Time(r.qso_time.clone())),
        ("freq_hz", Bind::Int(q.freq_hz)),
        ("band", Bind::text(&q.band)),
        ("mode", Bind::Text(Some(q.mode.clone()))),
        ("rst_sent", Bind::text(&q.rst_sent)),
        ("rst_rcvd", Bind::text(&q.rst_rcvd)),
        ("grid", Bind::text(&q.grid)),
        ("name", Bind::text(&q.name)),
        ("qth", Bind::text(&q.qth)),
        ("comment", Bind::text(&q.comment)),
        ("tx_pwr", Bind::Real(q.tx_pwr)),
        ("sfi", Bind::Int(q.solar.sfi)),
        ("k_index", Bind::Int(q.solar.k_index)),
        ("a_index", Bind::Int(q.solar.a_index)),
        ("prop_mode", Bind::text(&q.prop.prop_mode)),
        ("sat_name", Bind::text(&q.prop.sat_name)),
        ("band_rx", Bind::text(&q.prop.band_rx)),
        ("freq_rx", Bind::Int(q.prop.freq_rx)),
        ("vucc_grids", Bind::text(&q.prop.vucc_grids)),
        ("stx_string", Bind::text(&q.stx_string)),
        ("srx_string", Bind::text(&q.srx_string)),
        ("stx", Bind::Int(q.stx)),
        ("srx", Bind::Int(q.srx)),
        ("state", Bind::text(&q.state)),
        ("cnty", Bind::text(&q.cnty)),
        ("operator", Bind::text(&r.operator)),
        ("adif_extra", Bind::text(&r.adif_extra)),
    ];
    v.extend(refs_values(&q.refs, &q.dxcc));
    v.extend(qsl_values(&r.qsl, &r.upload, &r.card_sent));
    v.extend(station_values(&q.overrides));
    v
}

/// Zapytanie `INSERT` z jednym albo wieloma wierszami o tych samych kolumnach.
fn insert_sql(table: &str, rows: &[Values], tail: &str) -> String {
    let columns = rows[0].iter().map(|(c, _)| *c).collect::<Vec<_>>().join(", ");
    let mut n = 0;
    let values: Vec<String> = rows
        .iter()
        .map(|row| {
            let marks: Vec<String> = row
                .iter()
                .map(|(_, v)| {
                    n += 1;
                    v.mark(n)
                })
                .collect();
            format!("({})", marks.join(", "))
        })
        .collect();
    format!("INSERT INTO {table} ({columns}) VALUES {} {tail}", values.join(", "))
}

async fn insert(conn: &mut PgConnection, table: &str, rows: Vec<Values>, tail: &str) -> sqlx::Result<u64> {
    let mut q = sqlx::query(AssertSqlSafe(insert_sql(table, &rows, tail)));
    for (_, v) in rows.into_iter().flatten() {
        q = bind(q, v);
    }
    Ok(q.execute(conn).await?.rows_affected())
}

/// Wstawia QSO paczkami: jeden przebieg po sieci na paczkę zamiast na QSO.
async fn insert_records<'a>(conn: &mut PgConnection, records: impl Iterator<Item = &'a QsoRecord>, progress: Option<&AtomicU64>) -> Result<()> {
    let mut records = records.peekable();
    let mut done = 0;
    while records.peek().is_some() {
        let rows: Vec<Values> = records.by_ref().take(INSERT_ROWS).map(record_values).collect();
        done += rows.len() as u64;
        step(insert(conn, "qso", rows, "")).await?;
        if let Some(p) = progress {
            p.store(done, Ordering::Relaxed);
        }
    }
    Ok(())
}

/// `a = $1, b = $2` od numeru `first`.
fn assignments(v: &Values, first: usize) -> String {
    v.iter().enumerate().map(|(i, (c, b))| format!("{c} = {}", b.mark(first + i))).collect::<Vec<_>>().join(", ")
}

impl Columns for PgRow {
    fn text(&self, column: &str) -> Result<Option<String>> {
        let value = self.try_get_raw(column)?;
        if value.is_null() {
            return Ok(None);
        }
        let ty = value.type_info().name().to_owned();
        let decoded = match ty.as_str() {
            "UUID" => <Uuid as Decode<Postgres>>::decode(value).map(|v| v.to_string()),
            // Mikrosekundy od 2000-01-01 UTC, postać binarna `timestamptz`.
            "TIMESTAMPTZ" => value.as_bytes().and_then(|b| {
                let micros = i64::from_be_bytes(b.try_into()?);
                Ok(crate::time::format_utc(micros.div_euclid(1_000_000) + 946_684_800))
            }),
            _ => <String as Decode<Postgres>>::decode(value),
        };
        decoded.map(Some).map_err(|e| Error::Corrupt(format!("column {column}: {e}")))
    }

    fn int(&self, column: &str) -> Result<Option<i64>> {
        let value = self.try_get_raw(column)?;
        if value.is_null() {
            return Ok(None);
        }
        let ty = value.type_info().name().to_owned();
        let decoded = match ty.as_str() {
            "BOOL" => <bool as Decode<Postgres>>::decode(value).map(i64::from),
            "INT8" => <i64 as Decode<Postgres>>::decode(value),
            _ => <i32 as Decode<Postgres>>::decode(value).map(i64::from),
        };
        decoded.map(Some).map_err(|e| Error::Corrupt(format!("column {column}: {e}")))
    }

    fn real(&self, column: &str) -> Result<Option<f64>> {
        Ok(self.try_get(column)?)
    }
}

impl PgStore {
    pub(crate) fn new(config: PgConfig) -> Self {
        let pool = Mutex::new(new_pool(&config));
        PgStore { inner: Arc::new(Inner { config, pool, status: Mutex::default() }) }
    }

    pub(super) fn pool(&self) -> PgPool {
        lock(&self.inner.pool).clone()
    }

    /// Zmiany stanu połączenia od poprzedniego wywołania.
    pub fn take_events(&self) -> Vec<ConnectionEvent> {
        std::mem::take(&mut lock(&self.inner.status).1)
    }

    pub(crate) async fn close(&self) {
        // Zawieszone połączenie nie może wstrzymać zamknięcia logu.
        let _ = tokio::time::timeout(Duration::from_secs(2), self.pool().close()).await;
    }

    /// Zapisuje wynik działania w stanie połączenia; po jego utracie wymienia pulę.
    fn note<T>(&self, r: Result<T>) -> Result<T> {
        let r = r.map_err(|e| if let Error::Db(e) = e { classify(e) } else { e });
        let mut status = lock(&self.inner.status);
        match &r {
            Err(Error::ConnectionLost(reason)) => {
                *lock(&self.inner.pool) = new_pool(&self.inner.config);
                if !std::mem::replace(&mut status.0, true) {
                    status.1.push(ConnectionEvent::Lost(reason.clone()));
                }
            }
            Ok(_) if std::mem::take(&mut status.0) => status.1.push(ConnectionEvent::Restored),
            _ => {}
        }
        r
    }

    /// Działanie z limitem całości.
    async fn within<T>(&self, limit: Duration, f: impl Future<Output = Result<T>>) -> Result<T> {
        let r = tokio::time::timeout(limit, f).await.unwrap_or_else(|_| Err(Error::ConnectionLost(NO_ANSWER.to_owned())));
        self.note(r)
    }

    async fn single<T>(&self, f: impl Future<Output = Result<T>>) -> Result<T> {
        self.within(SINGLE_LIMIT, f).await
    }

    /// Zapytanie o wiele wierszy, czytanych strumieniowo; limit dotyczy oczekiwania na kolejny.
    async fn each(&self, sql: String, binds: Vec<Bind>, mut f: impl FnMut(&PgRow) -> Result<()>) -> Result<()> {
        let pool = self.pool();
        let r = async {
            let mut q = sqlx::query(AssertSqlSafe(sql));
            for b in binds {
                q = bind(q, b);
            }
            let mut rows = q.fetch(&pool);
            while let Some(row) = step(rows.try_next()).await? {
                f(&row)?;
            }
            Ok(())
        }
        .await;
        self.note(r)
    }

    async fn all<T>(&self, sql: String, binds: Vec<Bind>, read: impl Fn(&PgRow) -> Result<T>) -> Result<Vec<T>> {
        let mut out = Vec::new();
        self.each(sql, binds, |row| {
            out.push(read(row)?);
            Ok(())
        })
        .await?;
        Ok(out)
    }

    async fn one<T>(&self, sql: String, binds: Vec<Bind>, read: impl Fn(&PgRow) -> Result<T>) -> Result<Option<T>> {
        let pool = self.pool();
        self.single(async {
            let mut q = sqlx::query(AssertSqlSafe(sql));
            for b in binds {
                q = bind(q, b);
            }
            q.fetch_optional(&pool).await?.as_ref().map(read).transpose()
        })
        .await
    }

    /// Jedno polecenie zapisu; zwraca liczbę zmienionych wierszy.
    async fn execute(&self, sql: String, binds: Vec<Bind>) -> Result<u64> {
        let pool = self.pool();
        self.single(async {
            let mut q = sqlx::query(AssertSqlSafe(sql));
            for b in binds {
                q = bind(q, b);
            }
            Ok(q.execute(&pool).await?.rows_affected())
        })
        .await
    }

    async fn count(&self, sql: String, id: Uuid) -> Result<u64> {
        Ok(self.one(sql, vec![Bind::Id(Some(id))], |r| r.col::<i64>("n")).await?.unwrap_or(0) as u64)
    }

    /// Działanie z wielu zapytań; każde ma własny limit ([`step`]).
    async fn noted<T>(&self, f: impl Future<Output = Result<T>>) -> Result<T> {
        let r = f.await;
        self.note(r)
    }

    /// Transakcja; bez `commit` zmiany są wycofywane.
    async fn begin(&self, begin: &'static str) -> Result<sqlx::Transaction<'static, Postgres>> {
        let pool = self.pool();
        step(pool.begin_with(begin)).await
    }

    /// Zapis nowego QSO z jednym ponowieniem po utracie połączenia (D7); `false`, gdy
    /// `if_new` i takie QSO już jest.
    async fn save(&self, r: &QsoRecord, if_new: bool) -> Result<bool> {
        // Czy jakaś próba mogła dotrzeć do serwera.
        let mut sent = false;
        let mut lost = Error::ConnectionLost(NO_ANSWER.to_owned());
        for _ in 0..2 {
            let deadline = tokio::time::Instant::now() + SAVE_LIMIT;
            let pool = self.pool();
            let conn = tokio::time::timeout_at(deadline, pool.acquire()).await;
            let conn = conn.map_or_else(|_| Err(Error::ConnectionLost(NO_ANSWER.to_owned())), |r| r.map_err(classify));
            let written = match self.note(conn) {
                Ok(mut conn) => {
                    let again = std::mem::replace(&mut sent, true);
                    let r = tokio::time::timeout_at(deadline, write_new(&mut conn, r, if_new, again)).await;
                    self.note(r.unwrap_or_else(|_| Err(Error::ConnectionLost(NO_ANSWER.to_owned()))))
                }
                Err(e) => Err(e),
            };
            match written {
                Err(e @ Error::ConnectionLost(_)) => lost = e,
                // Pierwsza próba mogła się udać, a ponowienie odrzucił serwer.
                Err(_) if sent && matches!(lost, Error::SaveUnknown) => return Err(Error::SaveUnknown),
                r => return r,
            }
            if sent {
                lost = Error::SaveUnknown;
            }
        }
        Err(lost)
    }
}

/// Jedna próba zapisu nowego QSO. Ponowienie (`again`) daje ten sam wynik, gdy pierwsza się udała.
async fn write_new(conn: &mut PgConnection, r: &QsoRecord, if_new: bool, again: bool) -> Result<bool> {
    if !if_new {
        // Zero wierszy przy ponowieniu: pierwszy zapis dotarł.
        insert(conn, "qso", vec![record_values(r)], "ON CONFLICT (id) DO NOTHING").await?;
        return Ok(true);
    }
    let band = r.qso.band.as_deref().or_else(|| r.qso.freq_hz.and_then(crate::band::band_for_freq));
    let mut tx = sqlx::Connection::begin(conn).await?;
    // Równoczesne zapisy tego samego QSO sprawdzają duplikat po kolei.
    sqlx::query("SELECT pg_advisory_xact_lock($1)").bind(IF_NEW_LOCK).execute(&mut *tx).await?;
    if again && sqlx::query("SELECT 1 FROM qso WHERE id = $1").bind(r.id).fetch_optional(&mut *tx).await?.is_some() {
        return Ok(true);
    }
    let same = sqlx::query(
        "SELECT 1 FROM qso WHERE upper(call) = upper($1) AND qso_time = $2::text::timestamptz AND upper(mode) = upper($3)
             AND upper(coalesce(band, '')) = upper($4) LIMIT 1",
    )
    .bind(&r.qso.call)
    .bind(&r.qso_time)
    .bind(&r.qso.mode)
    .bind(band.unwrap_or_default())
    .fetch_optional(&mut *tx)
    .await?;
    if same.is_some() {
        return Ok(false);
    }
    insert(&mut tx, "qso", vec![record_values(r)], "").await?;
    tx.commit().await?;
    Ok(true)
}

async fn read_profiles(conn: &mut PgConnection) -> Result<Vec<QsoProfile>> {
    step(sqlx::query("SELECT * FROM qso_profile ORDER BY id").fetch_all(conn)).await?.iter().map(read_profile).collect()
}

async fn read_snapshot(conn: &mut PgConnection) -> Result<LogSnapshot> {
    let profiles = read_profiles(&mut *conn).await?;
    let sql = format!("SELECT q.*, {} FROM qso AS q ORDER BY q.qso_time, q.id", override_flags());
    let mut qsos = Vec::new();
    let mut rows = sqlx::query(AssertSqlSafe(sql)).fetch(&mut *conn);
    while let Some(row) = step(rows.try_next()).await? {
        let (q, extra) = read_with_extra(&row)?;
        qsos.push(record(q, extra));
    }
    Ok(LogSnapshot { profiles, qsos })
}

/// Blokuje zapis innych do tabel na czas planowania i zapisu; odczyty działają dalej (D5).
async fn lock_tables(conn: &mut PgConnection, tables: &str) -> Result<()> {
    let sql = format!("SET LOCAL lock_timeout = '25s'; LOCK TABLE {tables} IN SHARE ROW EXCLUSIVE MODE");
    step(sqlx::raw_sql(AssertSqlSafe(sql)).execute(conn)).await?;
    Ok(())
}

/// Pola dodatkowe podanych QSO bez pól `names`; tylko QSO, w których coś się zmienia.
async fn extras_without(conn: &mut PgConnection, ids: &[Uuid], names: &[&str]) -> Result<Vec<(Uuid, Option<String>)>> {
    let rows: Vec<(Uuid, String)> =
        step(sqlx::query_as("SELECT id, adif_extra FROM qso WHERE id = ANY($1) AND adif_extra IS NOT NULL FOR UPDATE").bind(ids).fetch_all(conn)).await?;
    Ok(rows
        .into_iter()
        .filter_map(|(id, old)| {
            let fields = crate::adif::decode_fields(&old);
            let all = fields.len();
            let kept: Vec<crate::adif::Field> = fields.into_iter().filter(|f| !names.contains(&f.name.as_str())).collect();
            (kept.len() != all).then(|| (id, crate::adif::encode_fields(&kept)))
        })
        .collect())
}

async fn write_extras(conn: &mut PgConnection, extras: Vec<(Uuid, Option<String>)>) -> Result<()> {
    if extras.is_empty() {
        return Ok(());
    }
    let (ids, values): (Vec<Uuid>, Vec<Option<String>>) = extras.into_iter().unzip();
    let q = sqlx::query("UPDATE qso SET adif_extra = t.extra FROM unnest($1::uuid[], $2::text[]) AS t (id, extra) WHERE qso.id = t.id");
    step(q.bind(ids).bind(values).execute(conn)).await?;
    Ok(())
}

fn columns_set(op: &str) -> String {
    STATION_FIELDS.iter().map(|f| format!("{} IS NOT NULL", f.column)).collect::<Vec<_>>().join(op)
}

impl ProfileRepository for PgStore {
    async fn insert_profile(&self, p: &QsoProfile) -> Result<()> {
        let pool = self.pool();
        self.single(async {
            insert(&mut *pool.acquire().await?, "qso_profile", vec![profile_values(p)], "").await?;
            Ok(())
        })
        .await
    }

    async fn get_profile(&self, id: Uuid) -> Result<Option<QsoProfile>> {
        self.one("SELECT * FROM qso_profile WHERE id = $1".into(), vec![Bind::Id(Some(id))], read_profile).await
    }

    async fn list_profiles(&self) -> Result<Vec<QsoProfile>> {
        self.all("SELECT * FROM qso_profile ORDER BY name COLLATE \"C\", id".into(), Vec::new(), read_profile).await
    }

    async fn update_profile(&self, p: &QsoProfile, mark_clublog: bool) -> Result<Option<u64>> {
        let pool = self.pool();
        self.single(async {
            let mut values: Values = vec![("name", Bind::Text(Some(p.name.clone())))];
            values.extend(station_values(&p.station));
            let sql = format!("UPDATE qso_profile SET {} WHERE id = $1 AND NOT locked", assignments(&values, 2));
            let mut tx = pool.begin().await?;
            let mut q = sqlx::query(AssertSqlSafe(sql)).bind(p.id);
            for (_, v) in values {
                q = bind(q, v);
            }
            if q.execute(&mut *tx).await?.rows_affected() != 1 {
                return Ok(None);
            }
            let mut marked = 0;
            if mark_clublog {
                marked = sqlx::query(
                    "UPDATE qso SET clublog_qso_upload_status = 'M'
                     WHERE profile_id = $1 AND station_call IS NULL AND clublog_qso_upload_status = 'Y'",
                )
                .bind(p.id)
                .execute(&mut *tx)
                .await?
                .rows_affected();
            }
            tx.commit().await?;
            Ok(Some(marked))
        })
        .await
    }

    async fn set_profile_locked(&self, id: Uuid, locked: bool) -> Result<bool> {
        let sql = "UPDATE qso_profile SET locked = $2 WHERE id = $1".into();
        Ok(self.execute(sql, vec![Bind::Id(Some(id)), Bind::Bool(locked)]).await? == 1)
    }

    async fn count_profile_qsos(&self, id: Uuid) -> Result<u64> {
        self.count("SELECT COUNT(*) AS n FROM qso WHERE profile_id = $1".into(), id).await
    }

    async fn count_qsos_inheriting(&self, id: Uuid, columns: &[&'static str]) -> Result<u64> {
        if columns.is_empty() {
            return Ok(0);
        }
        // Nazwy kolumn pochodzą wyłącznie z listy pól stacji.
        debug_assert!(columns.iter().all(|c| crate::station_fields::by_column(c).is_some()));
        let any_null = columns.iter().map(|c| format!("{c} IS NULL")).collect::<Vec<_>>().join(" OR ");
        self.count(format!("SELECT COUNT(*) AS n FROM qso WHERE profile_id = $1 AND ({any_null})"), id).await
    }

    async fn count_qsos_with_overrides(&self, id: Uuid) -> Result<u64> {
        self.count(format!("SELECT COUNT(*) AS n FROM qso WHERE profile_id = $1 AND ({})", columns_set(" OR ")), id).await
    }

    async fn clear_overrides(&self, id: Uuid) -> Result<u64> {
        let set = STATION_FIELDS.iter().map(|f| format!("{} = NULL", f.column)).collect::<Vec<_>>().join(", ");
        let sql = format!("UPDATE qso SET {set} WHERE profile_id = $1 AND ({})", columns_set(" OR "));
        self.noted(async {
            let mut tx = self.begin("BEGIN").await?;
            let n = step(sqlx::query(AssertSqlSafe(sql)).bind(id).execute(&mut *tx)).await?.rows_affected();
            step(tx.commit()).await?;
            Ok(n)
        })
        .await
    }

    async fn delete_profile_with_qsos(&self, id: Uuid) -> Result<u64> {
        self.noted(async {
            let mut tx = self.begin("BEGIN").await?;
            let n = step(sqlx::query("DELETE FROM qso WHERE profile_id = $1").bind(id).execute(&mut *tx)).await?.rows_affected();
            step(sqlx::query("DELETE FROM qso_profile WHERE id = $1").bind(id).execute(&mut *tx)).await?;
            step(tx.commit()).await?;
            Ok(n)
        })
        .await
    }

    async fn delete_profile_keep_qsos(&self, id: Uuid) -> Result<u64> {
        let set = STATION_FIELDS.iter().map(|f| format!("{0} = COALESCE(qso.{0}, p.{0})", f.column)).collect::<Vec<_>>().join(", ");
        let sql = format!("UPDATE qso SET {set}, profile_id = NULL FROM qso_profile AS p WHERE p.id = qso.profile_id AND qso.profile_id = $1");
        self.noted(async {
            let mut tx = self.begin("BEGIN").await?;
            let n = step(sqlx::query(AssertSqlSafe(sql)).bind(id).execute(&mut *tx)).await?.rows_affected();
            step(sqlx::query("DELETE FROM qso_profile WHERE id = $1").bind(id).execute(&mut *tx)).await?;
            step(tx.commit()).await?;
            Ok(n)
        })
        .await
    }
}

impl LogRepository for PgStore {
    async fn snapshot(&self) -> Result<LogSnapshot> {
        self.noted(async {
            let mut tx = self.begin("BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY").await?;
            read_snapshot(&mut tx).await
        }).await
    }

    async fn sync_import(&self, slave: &LogSnapshot, approved: &[ProfileQuestion]) -> Result<SyncOutcome> {
        self.noted(async {
            let mut tx = self.begin("BEGIN").await?;
            lock_tables(&mut tx, "qso_profile, qso").await?;
            let master = read_snapshot(&mut tx).await?;
            let plan = crate::sync::plan(&master, slave)?;
            if !crate::sync::is_approved(&plan.questions, approved) {
                return Ok(SyncOutcome::NeedsApproval(plan.questions));
            }
            for p in &plan.profiles {
                step(insert(&mut tx, "qso_profile", vec![profile_values(p)], "")).await?;
            }
            insert_records(&mut tx, plan.qsos.iter(), None).await?;
            step(tx.commit()).await?;
            Ok(SyncOutcome::Done(plan.report))
        })
        .await
    }

    async fn receive_profiles(&self, sent: &[QsoProfile], approved: &[ProfileQuestion]) -> Result<ProfilesOutcome> {
        self.noted(async {
            let mut tx = self.begin("BEGIN").await?;
            lock_tables(&mut tx, "qso_profile").await?;
            let present = read_profiles(&mut tx).await?;
            let plan = crate::sync::plan_profiles(&present, sent)?;
            if !crate::sync::is_approved(&plan.questions, approved) {
                return Ok(ProfilesOutcome::NeedsApproval(plan.questions));
            }
            for p in &plan.profiles {
                step(insert(&mut tx, "qso_profile", vec![profile_values(p)], "")).await?;
            }
            step(tx.commit()).await?;
            Ok(ProfilesOutcome::Done { created: plan.profiles.len() as u64, already_present: plan.already_present })
        })
        .await
    }

    async fn contest_qsos(&self, profile: Uuid) -> Result<Vec<crate::contest::ContestQso>> {
        let sql = "SELECT call, band, mode, dxcc, cont, cqz, ituz, stx, srx_string, contest_id,
                          station_call, my_dxcc, my_cq_zone, my_itu_zone
                   FROM qso_effective WHERE profile_id = $1 ORDER BY qso_time, id";
        self.all(sql.into(), vec![Bind::Id(Some(profile))], read_contest).await
    }

    async fn export_rows(&self, ids: Option<&[Uuid]>, f: ExportRow<'_>) -> Result<()> {
        let Some(ids) = ids else {
            return self
                .each(qso_select("ORDER BY e.qso_time, e.id"), Vec::new(), |row| {
                    let (q, extra) = read_with_extra(row)?;
                    f(q, extra)
                })
                .await;
        };
        self.noted(async {
            let mut tx = self.begin("BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY").await?;
            for chunk in ids.chunks(500) {
                let sql = qso_select("WHERE e.id = ANY($1) ORDER BY e.qso_time, e.id");
                for row in step(sqlx::query(AssertSqlSafe(sql)).bind(chunk).fetch_all(&mut *tx)).await? {
                    let (q, extra) = read_with_extra(&row)?;
                    f(q, extra)?;
                }
            }
            Ok(())
        })
        .await
    }

    async fn qso_modes_for(&self, call: &str, band: &str, profile: Uuid) -> Result<Vec<String>> {
        let pool = self.pool();
        self.single(async {
            Ok(sqlx::query_scalar("SELECT DISTINCT mode FROM qso WHERE call = $1 AND band = $2 AND profile_id = $3")
                .bind(call)
                .bind(band)
                .bind(profile)
                .fetch_all(&pool)
                .await?)
        })
        .await
    }
}

impl QsoRepository for PgStore {
    async fn insert_qso(&self, r: &QsoRecord) -> Result<()> {
        self.save(r, false).await.map(|_| ())
    }

    async fn insert_qsos(&self, records: &[QsoRecord], progress: Option<&AtomicU64>) -> Result<u64> {
        self.noted(async {
            let mut tx = self.begin("BEGIN").await?;
            insert_records(&mut tx, records.iter(), progress).await?;
            step(tx.commit()).await?;
            Ok(records.len() as u64)
        })
        .await
    }

    async fn insert_import(&self, items: &[ImportItem], contests: &ContestNames, progress: Option<&AtomicU64>) -> Result<ImportWrite> {
        self.noted(async {
            let mut tx = self.begin("BEGIN").await?;
            // Tylko profile: zapis QSO w innych kopiach nie czeka na import (D5).
            let mut profiles = if items.iter().any(|i| i.auto) {
                lock_tables(&mut tx, "qso_profile").await?;
                read_profiles(&mut tx).await?
            } else {
                Vec::new()
            };
            let known = profiles.len();
            let records: Vec<QsoRecord> = items.iter().map(|item| resolve_profile(item, &mut profiles, contests)).collect();
            for p in &profiles[known..] {
                step(insert(&mut tx, "qso_profile", vec![profile_values(p)], "")).await?;
            }
            insert_records(&mut tx, records.iter(), progress).await?;
            step(tx.commit()).await?;
            Ok(ImportWrite { imported: records.len() as u64, profiles_created: (profiles.len() - known) as u64 })
        })
        .await
    }

    async fn insert_qso_if_new(&self, r: &QsoRecord) -> Result<bool> {
        self.save(r, true).await
    }

    async fn adif_extra(&self, id: Uuid) -> Result<Option<String>> {
        let sql = "SELECT adif_extra FROM qso WHERE id = $1".into();
        Ok(self.one(sql, vec![Bind::Id(Some(id))], |r| r.col::<Option<String>>("adif_extra")).await?.flatten())
    }

    async fn dup_keys(&self) -> Result<Vec<DupKey>> {
        self.all("SELECT call, band, freq_hz, mode, qso_time FROM qso".into(), Vec::new(), read_dup_key).await
    }

    async fn get_qso(&self, id: Uuid) -> Result<Option<Qso>> {
        self.one(qso_select("WHERE e.id = $1"), vec![Bind::Id(Some(id))], read_qso).await
    }

    async fn profile_qsos(&self, profile: Uuid) -> Result<Vec<Qso>> {
        self.all(qso_select("WHERE e.profile_id = $1 ORDER BY e.qso_time, e.id"), vec![Bind::Id(Some(profile))], read_qso).await
    }

    async fn list_qsos(&self) -> Result<Vec<Qso>> {
        self.all(qso_select("ORDER BY e.qso_time, e.id"), Vec::new(), read_qso).await
    }

    async fn update_qso(&self, id: Uuid, e: &QsoEdit, upload: &UploadStatus, card_sent: &CardSent, adif_extra: Option<Option<String>>) -> Result<bool> {
        let mut v: Values = vec![
            ("call", Bind::Text(Some(e.call.clone()))),
            ("qso_time", Bind::Time(e.qso_time.clone())),
            ("freq_hz", Bind::Int(e.freq_hz)),
            ("band", Bind::text(&e.band)),
            ("mode", Bind::Text(Some(e.mode.clone()))),
            ("rst_sent", Bind::text(&e.rst_sent)),
            ("rst_rcvd", Bind::text(&e.rst_rcvd)),
            ("grid", Bind::text(&e.grid)),
            ("name", Bind::text(&e.name)),
            ("qth", Bind::text(&e.qth)),
            ("comment", Bind::text(&e.comment)),
            ("tx_pwr", Bind::Real(e.tx_pwr)),
            ("prop_mode", Bind::text(&e.prop_mode)),
            ("sat_name", Bind::text(&e.sat_name)),
            ("band_rx", Bind::text(&e.band_rx)),
            ("freq_rx", Bind::Int(e.freq_rx)),
            ("vucc_grids", Bind::text(&e.vucc_grids)),
            ("stx_string", Bind::text(&e.stx_string)),
            ("srx_string", Bind::text(&e.srx_string)),
            ("stx", Bind::Int(e.stx)),
            ("srx", Bind::Int(e.srx)),
            ("state", Bind::text(&e.state)),
            ("cnty", Bind::text(&e.cnty)),
        ];
        v.extend(refs_values(&e.refs, &e.dxcc));
        v.extend(qsl_values(&e.qsl, upload, card_sent));
        if let Some(extra) = adif_extra {
            v.push(("adif_extra", Bind::Text(extra)));
        }
        if let Some(profile) = e.profile_id {
            // Nowy profil: pola stacji tracą wyjątki i dziedziczą jego wartości.
            v.push(("profile_id", Bind::Id(Some(profile))));
            v.extend(station_values(&StationValues::new()));
        }
        let sql = format!("UPDATE qso SET {} WHERE id = $1", assignments(&v, 2));
        let binds = std::iter::once(Bind::Id(Some(id))).chain(v.into_iter().map(|(_, b)| b)).collect();
        Ok(self.execute(sql, binds).await? == 1)
    }

    async fn delete_qso(&self, id: Uuid) -> Result<bool> {
        Ok(self.execute("DELETE FROM qso WHERE id = $1".into(), vec![Bind::Id(Some(id))]).await? == 1)
    }

    async fn list_qso_rows(&self) -> Result<Vec<QsoRow>> {
        let mut out = Vec::new();
        let mut shared = SharedStations::new();
        self.each(row_select("::int", "ORDER BY e.qso_time, e.id"), Vec::new(), |row| {
            out.push(read_row(row, &mut shared)?);
            Ok(())
        })
        .await?;
        out.shrink_to_fit();
        Ok(out)
    }

    async fn get_qso_row(&self, id: Uuid) -> Result<Option<QsoRow>> {
        self.one(row_select("::int", "WHERE e.id = $1"), vec![Bind::Id(Some(id))], |row| read_row(row, &mut SharedStations::new())).await
    }

    async fn set_qso_override(&self, id: Uuid, column: &'static str, value: Option<Value>) -> Result<bool> {
        let field = crate::station_fields::by_column(column).ok_or_else(|| Error::UnknownField(column.to_owned()))?;
        let value = match field.ty {
            FieldType::Text => Bind::Text(value.and_then(|v| v.as_text().map(str::to_owned))),
            FieldType::Integer => Bind::Int(value.and_then(|v| if let Value::Integer(i) = v { Some(i) } else { None })),
        };
        let sql = format!("UPDATE qso SET {} = $2 WHERE id = $1", field.column);
        Ok(self.execute(sql, vec![Bind::Id(Some(id)), value]).await? == 1)
    }

    async fn qsos_without_dxcc(&self) -> Result<Vec<(Uuid, String)>> {
        let sql = "SELECT id, call FROM qso WHERE dxcc IS NULL ORDER BY qso_time, id".into();
        self.all(sql, Vec::new(), |r| Ok((parse_id(&r.col::<String>("id")?)?, r.col("call")?))).await
    }

    async fn fill_dxcc(&self, batch: &[(Uuid, DxccFields)]) -> Result<u64> {
        let ids: Vec<Uuid> = batch.iter().map(|(id, _)| *id).collect();
        let dxcc: Vec<Option<i32>> = batch.iter().map(|(_, d)| d.dxcc.map(i32::from)).collect();
        let cont: Vec<Option<String>> = batch.iter().map(|(_, d)| d.cont.clone()).collect();
        let cqz: Vec<Option<i32>> = batch.iter().map(|(_, d)| d.cqz.map(i32::from)).collect();
        let ituz: Vec<Option<i32>> = batch.iter().map(|(_, d)| d.ituz.map(i32::from)).collect();
        self.noted(async {
            let mut tx = self.begin("BEGIN").await?;
            let q = sqlx::query(
                "UPDATE qso SET dxcc = t.dxcc, cont = t.cont, cqz = t.cqz, ituz = t.ituz
                 FROM unnest($1::uuid[], $2::int[], $3::text[], $4::int[], $5::int[]) AS t (id, dxcc, cont, cqz, ituz)
                 WHERE qso.id = t.id AND qso.dxcc IS NULL",
            );
            let n = step(q.bind(ids).bind(dxcc).bind(cont).bind(cqz).bind(ituz).execute(&mut *tx)).await?.rows_affected();
            step(tx.commit()).await?;
            Ok(n)
        })
        .await
    }

    async fn worked_summary(&self) -> Result<Vec<WorkedRow>> {
        // Częstotliwość tylko dla QSO bez pasma, żeby grupowanie nie rozbijało się na kHz.
        let sql = "SELECT dxcc, band, CASE WHEN band IS NULL THEN freq_hz END AS freq, mode, cqz,
                          UPPER(cont) AS cnt, NULLIF(UPPER(TRIM(state)), '') AS st,
                          sota_ref, pota_ref, wwff_ref, iota,
                          bool_or(lotw_qsl_rcvd = 'Y' OR qsl_rcvd = 'Y') AS confirmed,
                          bool_or(eqsl_qsl_rcvd = 'Y') AS eqsl,
                          COUNT(*) AS qsos, MIN(qso_time) AS first,
                          COALESCE(q.station_call, p.station_call) AS own_call
                   FROM qso q LEFT JOIN qso_profile p ON p.id = q.profile_id
                   GROUP BY dxcc, band, freq, mode, cqz, cnt, st, sota_ref, pota_ref, wwff_ref, iota, own_call
                   ORDER BY dxcc NULLS FIRST, band COLLATE \"C\" NULLS FIRST, first";
        self.all(sql.into(), Vec::new(), read_worked).await
    }

    async fn vucc_rows(&self) -> Result<Vec<VuccRow>> {
        let sql = "SELECT id, qso_time, band, freq_hz, prop_mode, band_rx, freq_rx, grid, vucc_grids, my_grid, my_vucc_grids, profile_id, station_call,
                          (lotw_qsl_rcvd = 'Y' OR qsl_rcvd = 'Y') AS confirmed
                   FROM qso_effective";
        self.all(sql.into(), Vec::new(), read_vucc).await
    }

    async fn qso_match_rows(&self, source: QslSource) -> Result<Vec<MatchRow>> {
        let rcvd = match source {
            QslSource::Lotw => "lotw_qsl_rcvd",
            QslSource::Eqsl => "eqsl_qsl_rcvd",
        };
        let sql = format!(
            "SELECT id, call, qso_time, band, freq_hz, mode, dxcc, cqz, ituz, grid, state, cnty, iota,
                    prop_mode, sat_name, vucc_grids, band_rx, freq_rx, {rcvd} AS rcvd FROM qso"
        );
        Ok(self.all(sql, Vec::new(), read_match).await?.into_iter().flatten().collect())
    }

    async fn set_confirmations(&self, source: QslSource, items: &[(Uuid, String)], details: &[DetailsUpdate], sync: Option<(&str, &str)>) -> Result<u64> {
        let set = match source {
            QslSource::Lotw => "lotw_qsl_rcvd = 'Y', lotw_qslrdate = t.date",
            QslSource::Eqsl => "eqsl_qsl_rcvd = 'Y', eqsl_qslrdate = t.date",
        };
        let sql = format!("UPDATE qso SET {set} FROM unnest($1::uuid[], $2::text[]) AS t (id, date) WHERE qso.id = t.id");
        let (ids, dates): (Vec<Uuid>, Vec<String>) = items.iter().cloned().unzip();
        self.noted(async {
            let mut tx = self.begin("BEGIN").await?;
            let n = step(sqlx::query(AssertSqlSafe(sql)).bind(ids).bind(dates).execute(&mut *tx)).await?.rows_affected();
            for d in details {
                let q = sqlx::query(
                    "UPDATE qso SET cont = CASE WHEN $1::int IS NULL THEN cont ELSE $2::text END, dxcc = COALESCE($1::int, dxcc),
                         cqz = COALESCE($3::int, cqz), ituz = COALESCE($4::int, ituz), grid = COALESCE($5::text, grid),
                         state = COALESCE($6::text, state), cnty = COALESCE($7::text, cnty), iota = COALESCE($8::text, iota),
                         prop_mode = COALESCE($9::text, prop_mode), sat_name = COALESCE($10::text, sat_name), vucc_grids = COALESCE($11::text, vucc_grids)
                     WHERE id = $12",
                )
                .bind(d.set.dxcc.map(i32::from))
                .bind(&d.cont)
                .bind(d.set.cqz.map(i32::from))
                .bind(d.set.ituz.map(i32::from))
                .bind(&d.set.grid)
                .bind(&d.set.state)
                .bind(&d.set.cnty)
                .bind(&d.set.iota)
                .bind(&d.set.prop_mode)
                .bind(&d.set.sat_name)
                .bind(&d.set.vucc_grids)
                .bind(d.id);
                step(q.execute(&mut *tx)).await?;
            }
            if let Some((service, at)) = sync {
                let q = sqlx::query(
                    "INSERT INTO service_sync (service, last_download) VALUES ($1, $2)
                     ON CONFLICT (service) DO UPDATE SET last_download = excluded.last_download",
                );
                step(q.bind(service).bind(at).execute(&mut *tx)).await?;
            }
            step(tx.commit()).await?;
            Ok(n)
        })
        .await
    }

    async fn pending_uploads(&self, service: UploadService) -> Result<Vec<Qso>> {
        let (code, _) = service.columns();
        // Litery bez stanu „wysłane” i „nie wysyłać” (SentState::view).
        let done = match service {
            UploadService::Lotw | UploadService::Eqsl => "'Y', 'I'",
            UploadService::ClubLog => "'Y', 'N'",
        };
        self.all(qso_select(&format!("WHERE e.{code} IS NULL OR e.{code} NOT IN ({done}) ORDER BY e.qso_time, e.id")), Vec::new(), read_qso).await
    }

    async fn mark_uploaded(&self, service: UploadService, ids: &[Uuid], date: &str) -> Result<u64> {
        let (code, date_col) = service.columns();
        let (status_field, date_field) = service.adif_fields();
        let sql = format!("UPDATE qso SET {code} = 'Y', {date_col} = $2 WHERE id = ANY($1)");
        self.noted(async {
            let mut tx = self.begin("BEGIN").await?;
            let extras = extras_without(&mut tx, ids, &[status_field, date_field]).await?;
            write_extras(&mut tx, extras).await?;
            let n = step(sqlx::query(AssertSqlSafe(sql)).bind(ids).bind(date).execute(&mut *tx)).await?.rows_affected();
            step(tx.commit()).await?;
            Ok(n)
        })
        .await
    }

    async fn queued_cards(&self) -> Result<Vec<Qso>> {
        self.all(qso_select("WHERE e.qsl_sent = 'Q' ORDER BY e.qso_time, e.id"), Vec::new(), read_qso).await
    }

    async fn mark_cards_sent(&self, ids: &[Uuid], date: &str) -> Result<u64> {
        self.noted(async {
            let mut tx = self.begin("BEGIN").await?;
            let q = sqlx::query_scalar("UPDATE qso SET qsl_sent = 'Y', qslsdate = $2 WHERE id = ANY($1) AND qsl_sent = 'Q' RETURNING id");
            let marked: Vec<Uuid> = step(q.bind(ids).bind(date).fetch_all(&mut *tx)).await?;
            let extras = extras_without(&mut tx, &marked, &["QSL_SENT", "QSLSDATE"]).await?;
            write_extras(&mut tx, extras).await?;
            step(tx.commit()).await?;
            Ok(marked.len() as u64)
        })
        .await
    }

    async fn last_download(&self, service: &str) -> Result<Option<String>> {
        let sql = "SELECT last_download FROM service_sync WHERE service = $1".into();
        self.one(sql, vec![Bind::Text(Some(service.to_owned()))], |r| r.col("last_download")).await
    }
}

impl OperatorRepository for PgStore {
    async fn add_operator(&self, call: &str) -> Result<()> {
        let sql = "INSERT INTO operator (call) VALUES ($1) ON CONFLICT (call) DO NOTHING".into();
        self.execute(sql, vec![Bind::Text(Some(call.to_owned()))]).await?;
        Ok(())
    }

    async fn list_operators(&self) -> Result<Vec<String>> {
        self.all("SELECT call FROM operator ORDER BY call COLLATE \"C\"".into(), Vec::new(), |r| r.col("call")).await
    }
}
