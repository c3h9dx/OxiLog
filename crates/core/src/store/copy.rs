//! Lokalna kopia logu PostgreSQL i bufor nowych QSO w jednym pliku SQLite
//! (add-postgres-sync D3, D4).
//!
//! QSO z bufora jest zwykłym wierszem tabeli `qso`, a `pending_qso` tylko je oznacza, więc
//! zestawienia, duplikaty i eksport liczą je razem z kopią. Oba wpisy powstają w jednej transakcji.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use sqlx::{AssertSqlSafe, Row, SqliteConnection};
use uuid::Uuid;

use super::postgres::ServerState;
use super::sqlite::{insert_query, profile_insert_query, read_snapshot};
use super::*;
use crate::db::connect_sqlite_file;
use crate::log::Backend;

const TABLES: &str = "
CREATE TABLE IF NOT EXISTS pending_qso (
    qso_id TEXT PRIMARY KEY REFERENCES qso (id) ON DELETE CASCADE,
    state  TEXT NOT NULL CHECK (state IN ('waiting', 'uncertain', 'rejected')),
    reason TEXT
) STRICT;
CREATE TABLE IF NOT EXISTS pending_upload (
    qso_id  TEXT NOT NULL,
    service TEXT NOT NULL CHECK (service IN ('lotw', 'eqsl', 'clublog')),
    date    TEXT NOT NULL,
    PRIMARY KEY (qso_id, service)
) STRICT;
-- Chwila ostatniej pełnej migawki albo zmiany z serwera; brak wiersza = kopia niegotowa.
CREATE TABLE IF NOT EXISTS copy_state (
    id         INTEGER PRIMARY KEY CHECK (id = 1),
    updated_at TEXT NOT NULL
) STRICT;";

/// Stan QSO w buforze.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingState {
    /// Czeka na wysłanie; nie dotarło na serwer.
    Waiting,
    /// Mogło dotrzeć na serwer, więc do powrotu połączenia nie można go zmienić.
    Uncertain,
    /// Serwer je odrzucił.
    Rejected,
}

impl PendingState {
    fn as_str(self) -> &'static str {
        match self {
            PendingState::Waiting => "waiting",
            PendingState::Uncertain => "uncertain",
            PendingState::Rejected => "rejected",
        }
    }

    fn parse(s: &str) -> Result<Self> {
        match s {
            "waiting" => Ok(PendingState::Waiting),
            "uncertain" => Ok(PendingState::Uncertain),
            "rejected" => Ok(PendingState::Rejected),
            other => Err(Error::Corrupt(format!("unknown pending state {other}"))),
        }
    }
}

/// QSO w buforze.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingQso {
    pub id: Uuid,
    pub state: PendingState,
    /// Przyczyna odrzucenia, z serwera.
    pub reason: Option<String>,
}

/// QSO wzięte z bufora do wysłania.
pub(super) struct Outgoing {
    pub record: QsoRecord,
    pub profile: Option<QsoProfile>,
    /// Stan sprzed wysyłki.
    pub before: PendingState,
}

fn service_key(s: UploadService) -> &'static str {
    match s {
        UploadService::Lotw => "lotw",
        UploadService::Eqsl => "eqsl",
        UploadService::ClubLog => "clublog",
    }
}

/// Plik kopii logu o tym identyfikatorze.
pub(crate) fn copy_path(dir: &Path, log_id: Uuid) -> PathBuf {
    dir.join(format!("{log_id}.oxicache"))
}

/// Lokalna kopia logu.
#[derive(Debug, Clone)]
pub(super) struct LocalCopy {
    pub store: SqliteStore,
}

impl LocalCopy {
    /// Otwiera kopię logu, a gdy jej nie ma, zakłada pustą. Pliku, którego nie da się odczytać,
    /// nie usuwa, bo mogą w nim być QSO z bufora: zmienia mu nazwę i zwraca ją.
    pub async fn open_or_create(dir: &Path, log_id: Uuid, created_at: &str) -> Result<(LocalCopy, Option<PathBuf>)> {
        std::fs::create_dir_all(dir)?;
        let path = copy_path(dir, log_id);
        let mut damaged = None;
        if path.is_file() {
            match Self::open(dir, log_id).await {
                Ok(copy) => return Ok((copy, None)),
                Err(e) if is_damaged(&e) => {
                    let aside = path.with_extension(format!("damaged-{}", crate::time::now_utc().replace(':', "")));
                    set_aside(&path, &aside).await?;
                    damaged = Some(aside);
                }
                Err(e) => return Err(e),
            }
        }
        let pool = connect_sqlite_file(&path, true).await?;
        crate::migrate::migrate(&pool).await?;
        let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
        sqlx::raw_sql(TABLES).execute(&mut *tx).await?;
        // Druga kopia programu mogła założyć plik w tej samej chwili.
        sqlx::query("INSERT INTO log_meta (id, log_id, backend, created_at) VALUES (1, ?, ?, ?) ON CONFLICT (id) DO NOTHING")
            .bind(log_id.to_string())
            .bind(Backend::Postgres.as_str())
            .bind(created_at)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok((LocalCopy { store: SqliteStore::new(pool) }, damaged))
    }

    /// Otwiera istniejącą kopię.
    pub async fn open(dir: &Path, log_id: Uuid) -> Result<LocalCopy> {
        let path = copy_path(dir, log_id);
        if !path.is_file() {
            return Err(Error::LogNotFound(path));
        }
        let pool = connect_sqlite_file(&path, false).await?;
        let prepared = async {
            crate::migrate::migrate(&pool).await?;
            sqlx::raw_sql(TABLES).execute(&pool).await?;
            Ok(())
        };
        if let Err(e) = prepared.await {
            // Bez czekania plik zamyka się w tle, a na Windows otwartego nie da się przenieść.
            pool.close().await;
            return Err(e);
        }
        Ok(LocalCopy { store: SqliteStore::new(pool) })
    }

    /// Czas ostatniej aktualizacji; `None`, gdy kopia nigdy nie była gotowa.
    pub async fn updated_at(&self) -> Result<Option<String>> {
        Ok(sqlx::query_scalar("SELECT updated_at FROM copy_state WHERE id = 1").fetch_optional(self.store.pool()).await?)
    }

    pub async fn created_at(&self) -> Result<String> {
        Ok(sqlx::query_scalar("SELECT created_at FROM log_meta WHERE id = 1").fetch_one(self.store.pool()).await?)
    }

    /// Doprowadza kopię do stanu serwera w jednej transakcji. QSO z bufora i ich profile
    /// zostają. `own`: QSO tej kopii programu potwierdzone przez serwer już po migawce.
    pub async fn refresh(&self, server: &ServerState, own: &[QsoRecord]) -> Result<()> {
        let mut tx = self.store.pool().begin_with("BEGIN IMMEDIATE").await?;
        let pending = pending_ids(&mut tx).await?;
        let present = read_snapshot(&mut tx).await?;
        let mut present: HashMap<Uuid, QsoRecord> = present.qsos.into_iter().map(|r| (r.id, r)).collect();
        write_profiles(&mut tx, &server.log.profiles).await?;
        for r in &server.log.qsos {
            // Zapis tylko różnic: zwykle zmienia się mało, a transakcja wstrzymuje bufor.
            match present.remove(&r.id) {
                _ if pending.contains(&r.id) => {}
                Some(old) if old == *r => {}
                old => {
                    if old.is_some() {
                        delete(&mut tx, r.id).await?;
                    }
                    insert_query(r).execute(&mut *tx).await?;
                }
            }
        }
        for id in present.into_keys().filter(|id| !pending.contains(id)) {
            delete(&mut tx, id).await?;
        }
        for r in own {
            insert_missing(&mut tx, r).await?;
        }
        finish(&mut tx, server).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Nanosi zmiany `ids`: QSO obecne w `server` są zapisywane, a pozostałe usuwane.
    pub async fn apply(&self, ids: &[Uuid], server: &ServerState) -> Result<()> {
        let mut tx = self.store.pool().begin_with("BEGIN IMMEDIATE").await?;
        let pending = pending_ids(&mut tx).await?;
        write_profiles(&mut tx, &server.log.profiles).await?;
        for id in ids.iter().filter(|id| !pending.contains(*id)) {
            delete(&mut tx, *id).await?;
        }
        for r in server.log.qsos.iter().filter(|r| !pending.contains(&r.id)) {
            insert_query(r).execute(&mut *tx).await?;
        }
        finish(&mut tx, server).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Dopisuje QSO tej kopii programu zaraz po potwierdzeniu przez serwer.
    pub async fn add_own(&self, r: &QsoRecord) -> Result<()> {
        let mut conn = self.store.pool().acquire().await?;
        insert_missing(&mut conn, r).await
    }

    /// Zapisuje nowe QSO w buforze; `false`, gdy `if_new` i takie QSO już jest w kopii.
    pub async fn buffer(&self, r: &QsoRecord, state: PendingState, if_new: bool) -> Result<bool> {
        let mut tx = self.store.pool().begin_with("BEGIN IMMEDIATE").await?;
        if if_new && super::sqlite::same_qso(&mut tx, r).await? {
            return Ok(false);
        }
        insert_query(r).execute(&mut *tx).await?;
        set_state(&mut tx, r.id, state, None).await?;
        tx.commit().await?;
        Ok(true)
    }

    /// QSO z bufora, od najstarszego.
    pub async fn pending(&self) -> Result<Vec<PendingQso>> {
        let sql = "SELECT p.qso_id, p.state, p.reason FROM pending_qso AS p JOIN qso AS q ON q.id = p.qso_id ORDER BY q.qso_time, q.id";
        let rows = sqlx::query(sql).fetch_all(self.store.pool()).await?;
        rows.iter()
            .map(|r| {
                Ok(PendingQso {
                    id: parse_id(r.try_get("qso_id")?)?,
                    state: PendingState::parse(r.try_get("state")?)?,
                    reason: r.try_get("reason")?,
                })
            })
            .collect()
    }

    pub async fn state(&self, id: Uuid) -> Result<Option<PendingState>> {
        let s: Option<String> =
            sqlx::query_scalar("SELECT state FROM pending_qso WHERE qso_id = ?").bind(id.to_string()).fetch_optional(self.store.pool()).await?;
        s.as_deref().map(PendingState::parse).transpose()
    }

    pub async fn set_state(&self, id: Uuid, state: PendingState, reason: Option<&str>) -> Result<()> {
        set_state(&mut *self.store.pool().acquire().await?, id, state, reason).await
    }

    /// Odrzucone QSO znów czekają na wysłanie; zwraca ich liczbę.
    pub async fn retry_rejected(&self) -> Result<u64> {
        let r = sqlx::query("UPDATE pending_qso SET state = 'waiting', reason = NULL WHERE state = 'rejected'").execute(self.store.pool()).await?;
        Ok(r.rows_affected())
    }

    /// Bierze QSO do wysłania i od tej chwili uważa jego wynik za niepewny (D7). `None`, gdy
    /// użytkownik je w międzyczasie usunął.
    pub async fn take(&self, id: Uuid) -> Result<Option<Outgoing>> {
        let mut tx = self.store.pool().begin_with("BEGIN IMMEDIATE").await?;
        let before: Option<String> =
            sqlx::query_scalar("SELECT state FROM pending_qso WHERE qso_id = ?").bind(id.to_string()).fetch_optional(&mut *tx).await?;
        let Some(before) = before else { return Ok(None) };
        let sql = format!("SELECT q.*, {} FROM qso AS q WHERE q.id = ?", override_flags());
        let row = sqlx::query(AssertSqlSafe(sql)).bind(id.to_string()).fetch_one(&mut *tx).await?;
        let (q, extra) = read_with_extra(&row)?;
        let record = record(q, extra);
        let profile = match record.profile_id {
            Some(p) => {
                let row = sqlx::query("SELECT * FROM qso_profile WHERE id = ?").bind(p.to_string()).fetch_optional(&mut *tx).await?;
                row.as_ref().map(read_profile).transpose()?
            }
            None => None,
        };
        set_state(&mut tx, id, PendingState::Uncertain, None).await?;
        tx.commit().await?;
        Ok(Some(Outgoing { record, profile, before: PendingState::parse(&before)? }))
    }

    /// Serwer potwierdził QSO: zostaje w kopii jako zwykłe.
    pub async fn sent(&self, id: Uuid) -> Result<()> {
        sqlx::query("DELETE FROM pending_qso WHERE qso_id = ?").bind(id.to_string()).execute(self.store.pool()).await?;
        Ok(())
    }

    /// Zapamiętuje QSO przyjęte przez serwis, żeby zapisać ich stan na serwerze po powrocie
    /// połączenia; w kopii są od razu „wysłane”.
    pub async fn remember_uploads(&self, service: UploadService, ids: &[Uuid], date: &str) -> Result<u64> {
        let mut tx = self.store.pool().begin().await?;
        for id in ids {
            sqlx::query("INSERT INTO pending_upload (qso_id, service, date) VALUES (?, ?, ?) ON CONFLICT (qso_id, service) DO UPDATE SET date = excluded.date")
                .bind(id.to_string())
                .bind(service_key(service))
                .bind(date)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        self.store.mark_uploaded(service, ids, date).await
    }

    /// Niezapisane na serwerze stany „wysłane”, w grupach z jednym serwisem i datą.
    pub async fn uploads(&self) -> Result<Vec<(UploadService, String, Vec<Uuid>)>> {
        let mut out = Vec::new();
        for service in UploadService::ALL {
            let rows: Vec<(String, String)> = sqlx::query_as("SELECT date, qso_id FROM pending_upload WHERE service = ? ORDER BY date")
                .bind(service_key(service))
                .fetch_all(self.store.pool())
                .await?;
            for (date, id) in rows {
                let id = parse_id(&id)?;
                match out.last_mut() {
                    Some((s, d, ids)) if *s == service && *d == date => Vec::push(ids, id),
                    _ => out.push((service, date, vec![id])),
                }
            }
        }
        Ok(out)
    }

    pub async fn forget_uploads(&self, service: UploadService, ids: &[Uuid]) -> Result<()> {
        let mut tx = self.store.pool().begin().await?;
        for id in ids {
            sqlx::query("DELETE FROM pending_upload WHERE qso_id = ? AND service = ?")
                .bind(id.to_string())
                .bind(service_key(service))
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        Ok(())
    }
}

/// Zmienia nazwę pliku kopii razem z `-wal` i `-shm`. Mogą w nich być QSO z bufora, więc gdy
/// któregoś nie da się przenieść, wszystkie wracają pod starą nazwę.
async fn set_aside(path: &Path, aside: &Path) -> Result<()> {
    let with = |p: &Path, suffix: &str| PathBuf::from(format!("{}{suffix}", p.display()));
    let mut moved: Vec<(PathBuf, PathBuf)> = Vec::new();
    for suffix in ["", "-wal", "-shm"] {
        let (from, to) = (with(path, suffix), with(aside, suffix));
        if !from.exists() {
            continue;
        }
        if let Err(e) = rename_when_free(&from, &to).await {
            for (from, to) in moved.iter().rev() {
                let _ = rename_when_free(to, from).await;
            }
            return Err(e.into());
        }
        moved.push((from, to));
    }
    Ok(())
}

/// Zmiana nazwy pliku. Na Windows czeka do 2 s, aż zamknie go nieudane połączenie albo inny
/// program (np. antywirus); w innych systemach otwarty plik nie przeszkadza.
async fn rename_when_free(from: &Path, to: &Path) -> std::io::Result<()> {
    const STEP: std::time::Duration = std::time::Duration::from_millis(50);
    // Odmowa dostępu, plik używany przez inny proces, zablokowany fragment pliku.
    let in_use = |e: &std::io::Error| cfg!(windows) && matches!(e.raw_os_error(), Some(5 | 32 | 33));
    for _ in 0..40 {
        match std::fs::rename(from, to) {
            Err(e) if in_use(&e) => tokio::time::sleep(STEP).await,
            done => return done,
        }
    }
    std::fs::rename(from, to)
}

/// Plik, który nie jest bazą, jest uszkodzony albo nie jest kopią logu.
fn is_damaged(e: &Error) -> bool {
    match e {
        Error::NotALog | Error::Corrupt(_) => true,
        // Pierwsza cyfra kodu: 11 = uszkodzona baza, 26 = plik nie jest bazą.
        Error::Db(sqlx::Error::Database(db)) => db.code().and_then(|c| c.parse::<u32>().ok()).is_some_and(|c| matches!(c & 0xff, 11 | 26)),
        _ => false,
    }
}

async fn pending_ids(conn: &mut SqliteConnection) -> Result<HashSet<Uuid>> {
    let ids: Vec<String> = sqlx::query_scalar("SELECT qso_id FROM pending_qso").fetch_all(conn).await?;
    ids.iter().map(|id| parse_id(id)).collect()
}

async fn set_state(conn: &mut SqliteConnection, id: Uuid, state: PendingState, reason: Option<&str>) -> Result<()> {
    sqlx::query(
        "INSERT INTO pending_qso (qso_id, state, reason) VALUES (?, ?, ?)
         ON CONFLICT (qso_id) DO UPDATE SET state = excluded.state, reason = excluded.reason",
    )
    .bind(id.to_string())
    .bind(state.as_str())
    .bind(reason)
    .execute(conn)
    .await?;
    Ok(())
}

async fn delete(conn: &mut SqliteConnection, id: Uuid) -> Result<()> {
    sqlx::query("DELETE FROM qso WHERE id = ?").bind(id.to_string()).execute(conn).await?;
    Ok(())
}

async fn insert_missing(conn: &mut SqliteConnection, r: &QsoRecord) -> Result<()> {
    if sqlx::query("SELECT 1 FROM qso WHERE id = ?").bind(r.id.to_string()).fetch_optional(&mut *conn).await?.is_none() {
        insert_query(r).execute(conn).await?;
    }
    Ok(())
}

/// Dodaje i zmienia profile; usuwa je dopiero [`finish`], gdy żadne QSO już ich nie używa.
async fn write_profiles(conn: &mut SqliteConnection, profiles: &[QsoProfile]) -> Result<()> {
    let rows = sqlx::query("SELECT * FROM qso_profile").fetch_all(&mut *conn).await?;
    let present: Vec<QsoProfile> = rows.iter().map(read_profile).collect::<Result<_>>()?;
    let set: String = STATION_FIELDS.iter().map(|f| format!(", {0} = n.{0}", f.column)).collect();
    for p in profiles.iter().filter(|p| !present.contains(p)) {
        if !present.iter().any(|old| old.id == p.id) {
            profile_insert_query(p).execute(&mut *conn).await?;
            continue;
        }
        // Zmiana przez wiersz tymczasowy: ten sam zapis pól co przy dodaniu.
        let new = QsoProfile { id: crate::model::new_id(), ..p.clone() };
        profile_insert_query(&new).execute(&mut *conn).await?;
        let sql = format!("UPDATE qso_profile SET name = n.name, locked = n.locked{set} FROM qso_profile AS n WHERE n.id = ? AND qso_profile.id = ?");
        sqlx::query(AssertSqlSafe(sql)).bind(new.id.to_string()).bind(p.id.to_string()).execute(&mut *conn).await?;
        sqlx::query("DELETE FROM qso_profile WHERE id = ?").bind(new.id.to_string()).execute(&mut *conn).await?;
    }
    Ok(())
}

/// Usuwa profile i operatorów, których nie ma na serwerze ani w buforze, i zapisuje czas.
async fn finish(conn: &mut SqliteConnection, server: &ServerState) -> Result<()> {
    let keep: HashSet<Uuid> = server.log.profiles.iter().map(|p| p.id).collect();
    let ids: Vec<String> = sqlx::query_scalar("SELECT id FROM qso_profile").fetch_all(&mut *conn).await?;
    for id in ids {
        if !keep.contains(&parse_id(&id)?) {
            sqlx::query("DELETE FROM qso_profile WHERE id = ?1 AND NOT EXISTS (SELECT 1 FROM qso WHERE profile_id = ?1)").bind(id).execute(&mut *conn).await?;
        }
    }
    let calls: Vec<String> = sqlx::query_scalar("SELECT call FROM operator").fetch_all(&mut *conn).await?;
    for call in calls.iter().filter(|c| !server.operators.contains(c)) {
        sqlx::query(
            "DELETE FROM operator WHERE call = ?1 AND NOT EXISTS (SELECT 1 FROM pending_qso AS p JOIN qso AS q ON q.id = p.qso_id WHERE q.operator = ?1)",
        )
        .bind(call)
        .execute(&mut *conn)
        .await?;
    }
    for call in server.operators.iter().filter(|c| !calls.contains(c)) {
        sqlx::query("INSERT INTO operator (call) VALUES (?)").bind(call).execute(&mut *conn).await?;
    }
    sqlx::query("INSERT INTO copy_state (id, updated_at) VALUES (1, ?) ON CONFLICT (id) DO UPDATE SET updated_at = excluded.updated_at")
        .bind(crate::time::now_utc())
        .execute(conn)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::new_id;

    fn profile(name: &str) -> QsoProfile {
        QsoProfile { id: new_id(), name: name.into(), locked: false, station: StationValues::new().with("station_call", "SP9XYZ").unwrap() }
    }

    fn qso(call: &str, time: &str, profile: Option<Uuid>) -> QsoRecord {
        QsoRecord {
            id: new_id(),
            profile_id: profile,
            qso_time: format!("2026-12-25T{time}Z"),
            operator: None,
            qso: NewQso { call: call.into(), band: Some("20M".into()), mode: "CW".into(), ..Default::default() },
            qsl: Default::default(),
            upload: Default::default(),
            card_sent: Default::default(),
            adif_extra: Some("<APP_X:1>1".into()),
        }
    }

    fn server(profiles: &[&QsoProfile], qsos: &[&QsoRecord], operators: &[&str]) -> ServerState {
        ServerState {
            log: LogSnapshot { profiles: profiles.iter().map(|p| (*p).clone()).collect(), qsos: qsos.iter().map(|q| (*q).clone()).collect() },
            operators: operators.iter().map(|s| s.to_string()).collect(),
        }
    }

    async fn new_copy() -> (tempfile::TempDir, Uuid, LocalCopy) {
        let (dir, id) = (tempfile::tempdir().unwrap(), new_id());
        let (copy, damaged) = LocalCopy::open_or_create(dir.path(), id, "2026-12-01T00:00:00Z").await.unwrap();
        assert_eq!((damaged, copy.updated_at().await.unwrap()), (None, None), "pusta kopia nie jest gotowa");
        (dir, id, copy)
    }

    async fn calls(copy: &LocalCopy) -> Vec<String> {
        copy.store.list_qsos().await.unwrap().into_iter().map(|q| q.call).collect()
    }

    #[tokio::test]
    async fn odswiezenie_z_buforem() {
        let (_dir, _, copy) = new_copy().await;
        let (home, sota) = (profile("Dom"), profile("SOTA"));
        let (a, b, c) = (qso("DL1A", "10:00:00", Some(home.id)), qso("DL1B", "10:01:00", None), qso("DL1C", "10:02:00", Some(sota.id)));
        copy.refresh(&server(&[&home, &sota], &[&a, &b, &c], &["SP9A", "SP9B"]), &[]).await.unwrap();
        let snapshot = copy.store.snapshot().await.unwrap();
        assert_eq!(snapshot.qsos, [a.clone(), b.clone(), c.clone()]);
        assert_eq!(snapshot.profiles.len(), 2);

        let waiting = QsoRecord { operator: Some("SP9C".into()), ..qso("DL9W", "11:00:00", Some(sota.id)) };
        assert!(copy.buffer(&waiting, PendingState::Waiting, false).await.unwrap());
        copy.store.add_operator("SP9C").await.unwrap();
        // Serwer: zmieniony znak i profil, usunięte QSO, profil „SOTA” i operator; własne QSO po migawce.
        let mut changed = a.clone();
        changed.qso.call = "DL1AA".into();
        let renamed = QsoProfile { name: "Dom 2".into(), locked: true, station: home.station.clone().with("my_grid", "JO90AB").unwrap(), ..home.clone() };
        let own = qso("DL1OWN", "12:00:00", None);
        copy.refresh(&server(&[&renamed], &[&changed, &b], &["SP9A"]), std::slice::from_ref(&own)).await.unwrap();
        assert_eq!(calls(&copy).await, ["DL1AA", "DL1B", "DL9W", "DL1OWN"]);
        assert_eq!(copy.store.get_profile(home.id).await.unwrap(), Some(renamed));
        assert!(copy.store.get_profile(sota.id).await.unwrap().is_some(), "profil QSO z bufora zostaje");
        assert_eq!(copy.store.list_operators().await.unwrap(), ["SP9A", "SP9C"]);
        assert_eq!(copy.pending().await.unwrap(), [PendingQso { id: waiting.id, state: PendingState::Waiting, reason: None }]);

        // Zmiany z powiadomienia: poprawione, usunięte i QSO z bufora, którego nie wolno ruszyć.
        let fixed = qso("DL1BB", "10:01:00", None);
        let fixed = QsoRecord { id: b.id, ..fixed };
        copy.apply(&[a.id, b.id, waiting.id], &server(&[], &[&fixed], &["SP9A"])).await.unwrap();
        assert_eq!(calls(&copy).await, ["DL1BB", "DL9W", "DL1OWN"]);
        assert_eq!(copy.store.list_profiles().await.unwrap().len(), 1);

        let out = copy.take(waiting.id).await.unwrap().unwrap();
        assert_eq!((&out.record, out.profile.map(|p| p.name), out.before), (&waiting, Some("SOTA".into()), PendingState::Waiting));
        assert_eq!(copy.state(waiting.id).await.unwrap(), Some(PendingState::Uncertain));
        copy.sent(waiting.id).await.unwrap();
        assert!(copy.pending().await.unwrap().is_empty() && calls(&copy).await.contains(&"DL9W".to_owned()));
    }

    #[tokio::test]
    async fn przerwane_odswiezenie_zostawia_poprzednia_kopie() {
        let (_dir, _, copy) = new_copy().await;
        let (a, b) = (qso("DL1A", "10:00:00", None), qso("DL1B", "10:01:00", None));
        copy.refresh(&server(&[], &[&a], &[]), &[]).await.unwrap();
        let fail = "CREATE TRIGGER fail BEFORE INSERT ON qso WHEN NEW.call = 'DL1B' BEGIN SELECT RAISE(ABORT, 'test'); END";
        sqlx::query(fail).execute(copy.store.pool()).await.unwrap();
        assert!(copy.refresh(&server(&[&profile("Dom")], &[&b], &["SP9A"]), &[]).await.is_err());
        assert_eq!(calls(&copy).await, ["DL1A"]);
        assert!(copy.store.list_profiles().await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn stany_wyslania_czekaja_na_serwer() {
        let (dir, id, copy) = new_copy().await;
        let qsos = [qso("DL1A", "10:00:00", None), qso("DL1B", "10:01:00", None), qso("DL1C", "10:02:00", None)];
        copy.refresh(&server(&[], &[&qsos[0], &qsos[1], &qsos[2]], &[]), &[]).await.unwrap();
        copy.remember_uploads(UploadService::Lotw, &[qsos[0].id, qsos[1].id], "20261225").await.unwrap();
        copy.remember_uploads(UploadService::ClubLog, &[qsos[2].id], "20261224").await.unwrap();
        assert_eq!(copy.store.get_qso(qsos[0].id).await.unwrap().unwrap().upload.lotw, SentState { code: Some('Y'), date: Some("20261225".into()) });
        copy.store.pool().close().await;
        let copy = LocalCopy::open(dir.path(), id).await.unwrap();
        let uploads = copy.uploads().await.unwrap();
        assert_eq!(uploads.iter().map(|(s, d, ids)| (*s, d.as_str(), ids.len())).collect::<Vec<_>>(), [(UploadService::Lotw, "20261225", 2), (UploadService::ClubLog, "20261224", 1)]);
        copy.forget_uploads(UploadService::Lotw, &uploads[0].2).await.unwrap();
        assert_eq!(copy.uploads().await.unwrap().len(), 1);
    }

    /// „Otwarcie pliku kopii” i uszkodzona kopia, która nie znika.
    #[tokio::test]
    async fn plik_kopii() {
        let (dir, id, copy) = new_copy().await;
        copy.store.pool().close().await;
        let path = copy_path(dir.path(), id);
        assert!(matches!(crate::Log::open_sqlite(&path).await, Err(Error::LocalCopy)));

        std::fs::write(&path, "to nie jest baza SQLite, tylko zwykły tekst w pliku kopii logu").unwrap();
        let (copy, damaged) = LocalCopy::open_or_create(dir.path(), id, "2026-12-01T00:00:00Z").await.unwrap();
        assert!(std::fs::read_to_string(damaged.unwrap()).unwrap().starts_with("to nie jest baza"));
        assert!(calls(&copy).await.is_empty());
    }

    /// Plik zajęty zależy od chwili zamknięcia połączenia, stąd powtórzenia. Uszkodzenie jest raz
    /// w nagłówku (błąd przy łączeniu), a raz obca baza (błąd po połączeniu).
    #[tokio::test]
    async fn uszkodzona_kopia_wielokrotnie() {
        for round in 0..40 {
            let (dir, id) = (tempfile::tempdir().unwrap(), new_id());
            let path = copy_path(dir.path(), id);
            if round % 2 == 0 {
                std::fs::write(&path, "to nie jest baza SQLite, tylko zwykły tekst w pliku kopii logu").unwrap();
            } else {
                let pool = connect_sqlite_file(&path, true).await.unwrap();
                sqlx::raw_sql("CREATE TABLE obca (x)").execute(&pool).await.unwrap();
                pool.close().await;
            }
            let (copy, damaged) = LocalCopy::open_or_create(dir.path(), id, "2026-12-01T00:00:00Z").await.unwrap_or_else(|e| panic!("{round}: {e:?}"));
            assert!(damaged.is_some_and(|p| p.is_file()) && calls(&copy).await.is_empty(), "{round}");
            copy.store.pool().close().await;
        }
    }

    #[tokio::test]
    async fn odlozenie_wszystkich_plikow_albo_zadnego() {
        let dir = tempfile::tempdir().unwrap();
        let file = |name: &str| dir.path().join(name);
        for name in ["log", "log-wal", "log-shm"] {
            std::fs::write(file(name), name).unwrap();
        }
        // Niepusty katalog o nazwie docelowej nie pozwala przenieść `-shm`.
        std::fs::create_dir_all(file("bok-shm").join("x")).unwrap();
        assert!(set_aside(&file("log"), &file("bok")).await.is_err());
        for name in ["log", "log-wal", "log-shm"] {
            assert_eq!(std::fs::read_to_string(file(name)).unwrap(), name, "wraca pod starą nazwę");
        }
        std::fs::remove_dir_all(file("bok-shm")).unwrap();
        set_aside(&file("log"), &file("bok")).await.unwrap();
        for suffix in ["", "-wal", "-shm"] {
            assert_eq!(std::fs::read_to_string(file(&format!("bok{suffix}"))).unwrap(), format!("log{suffix}"));
            assert!(!file(&format!("log{suffix}")).exists());
        }
    }

    /// Plik otwarty bez zgody na zmianę nazwy, jak przez SQLite, jest przenoszony po zamknięciu.
    #[cfg(windows)]
    #[tokio::test]
    async fn plik_zajety_na_windows() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = tempfile::tempdir().unwrap();
        let (from, to) = (dir.path().join("log"), dir.path().join("bok"));
        std::fs::write(&from, "x").unwrap();
        let held = std::fs::OpenOptions::new().read(true).share_mode(0).open(&from).unwrap();
        assert_eq!(std::fs::rename(&from, &to).unwrap_err().raw_os_error(), Some(32));
        let release = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(300));
            drop(held);
        });
        set_aside(&from, &to).await.unwrap();
        release.join().unwrap();
        assert!(to.is_file() && !from.exists());
    }
}
