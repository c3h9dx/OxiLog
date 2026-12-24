//! Połączenie z logiem w PostgreSQL: dane połączenia, stan bazy, schemat i podział błędów
//! (add-postgres-backend D4, D6, D8).

use std::fmt;
use std::time::Duration;

use sqlx::postgres::{PgConnectOptions, PgSslMode};
use sqlx::{Connection, PgConnection};

use crate::error::{Error, Result};
use crate::migrate::{POSTGRES_MIGRATIONS, known_version};

pub const DEFAULT_PORT: u16 = 5432;
/// Najdłuższe łączenie z serwerem.
pub const CONNECT_LIMIT: Duration = Duration::from_secs(5);
/// Najdłuższe jedno zapytanie w działaniach na wielu rekordach.
pub(crate) const STEP_LIMIT: Duration = Duration::from_secs(30);
/// Klucz blokady, pod którą powstaje schemat (dowolna stała liczba).
const SCHEMA_LOCK: i64 = 0x6f78_696c_6f67;

/// Szyfrowanie połączenia. Bez trybu „spróbuj”, bo po cichu rezygnuje z szyfrowania (D8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum PgTls {
    /// Szyfrowane, certyfikat i nazwa serwera sprawdzone w magazynie systemu.
    #[default]
    Verify,
    /// Szyfrowane, bez sprawdzenia certyfikatu.
    Encrypt,
    /// Nieszyfrowane.
    Off,
}

impl PgTls {
    pub const ALL: [PgTls; 3] = [PgTls::Verify, PgTls::Encrypt, PgTls::Off];
}

/// Dane połączenia z bazą logu.
#[derive(Clone, PartialEq, Eq)]
pub struct PgConfig {
    pub host: String,
    pub port: u16,
    pub database: String,
    pub user: String,
    pub password: String,
    pub tls: PgTls,
    /// Schemat bazy z tabelami logu: zawsze `public`; inny tylko w testach, które dzielą bazę.
    #[doc(hidden)]
    pub schema: String,
}

impl PgConfig {
    pub fn new(host: &str, port: u16, database: &str, user: &str, password: &str, tls: PgTls) -> Self {
        PgConfig {
            host: host.to_owned(),
            port,
            database: database.to_owned(),
            user: user.to_owned(),
            password: password.to_owned(),
            tls,
            schema: "public".to_owned(),
        }
    }

    pub(crate) fn options(&self) -> PgConnectOptions {
        let mut o = PgConnectOptions::new_without_pgpass()
            .host(&self.host)
            .port(self.port)
            .database(&self.database)
            .username(&self.user)
            .ssl_mode(match self.tls {
                PgTls::Verify => PgSslMode::VerifyFull,
                PgTls::Encrypt => PgSslMode::Require,
                PgTls::Off => PgSslMode::Disable,
            })
            .application_name("OxiLog")
            // Zapis, który czeka na blokadę innej kopii, ma dostać odpowiedź serwera, zanim
            // program uzna połączenie za utracone (D5).
            .options([("search_path", self.schema.as_str()), ("lock_timeout", "2s")]);
        if !self.password.is_empty() {
            o = o.password(&self.password);
        }
        o
    }

    /// Jedno połączenie z limitem czasu i dokładną przyczyną błędu.
    async fn connect(&self) -> Result<PgConnection> {
        match tokio::time::timeout(CONNECT_LIMIT, PgConnection::connect_with(&self.options())).await {
            Ok(r) => r.map_err(classify),
            Err(_) => Err(Error::ConnectionLost(NO_ANSWER.to_owned())),
        }
    }
}

/// Bez hasła, żeby nie trafiło do Dziennika ani komunikatów.
impl fmt::Debug for PgConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PgConfig")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("database", &self.database)
            .field("user", &self.user)
            .field("tls", &self.tls)
            .finish_non_exhaustive()
    }
}

pub(crate) const NO_ANSWER: &str = "no answer from the server";

/// Dowolne polecenie SQL, tylko dla testów.
#[doc(hidden)]
pub async fn execute_raw(config: &PgConfig, sql: &str) -> Result<()> {
    let mut conn = config.connect().await?;
    sqlx::raw_sql(sqlx::AssertSqlSafe(sql.to_owned())).execute(&mut conn).await.map_err(classify)?;
    Ok(())
}

/// Co jest w bazie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PgState {
    /// Brak tabel: można utworzyć log.
    Empty,
    /// Log, który ta wersja programu otworzy.
    Log,
    /// Tabele, które nie są logiem.
    Foreign,
    /// Log z nowszej wersji programu.
    TooNew { found: i64, known: i64 },
}

/// Sprawdza bazę bez zmieniania czegokolwiek.
pub async fn probe(config: &PgConfig) -> Result<PgState> {
    let mut conn = config.connect().await?;
    let state = limit(async {
        let mut tx = conn.begin_with("BEGIN READ ONLY").await?;
        state(&mut tx, &config.schema).await
    })
    .await;
    let _ = tokio::time::timeout(Duration::from_secs(1), conn.close()).await;
    state
}

async fn state(conn: &mut PgConnection, schema: &str) -> Result<PgState> {
    // Obiekty rozszerzeń serwera (np. pg_stat_statements) nie czynią bazy obcą.
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT c.relname::text FROM pg_class AS c JOIN pg_namespace AS n ON n.oid = c.relnamespace
         WHERE c.relkind IN ('r', 'p', 'v', 'm', 'f')
           AND CASE WHEN $1 = 'public' THEN n.nspname <> 'information_schema' AND n.nspname NOT LIKE 'pg\\_%' ELSE n.nspname = $1 END
           AND NOT EXISTS (SELECT 1 FROM pg_depend AS d WHERE d.objid = c.oid AND d.classid = 'pg_class'::regclass AND d.deptype = 'e')",
    )
    .bind(schema)
    .fetch_all(&mut *conn)
    .await?;
    if tables.is_empty() {
        return Ok(PgState::Empty);
    }
    let own: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM information_schema.columns
         WHERE table_schema = $1 AND (table_name, column_name) IN (('schema_meta', 'version'), ('log_meta', 'log_id'), ('qso', 'qso_time'))",
    )
    .bind(schema)
    .fetch_one(&mut *conn)
    .await?;
    if own < 3 {
        return Ok(PgState::Foreign);
    }
    let version: Option<i32> = sqlx::query_scalar("SELECT version FROM schema_meta WHERE id = 1").fetch_optional(&mut *conn).await?;
    let known = known_version();
    Ok(match version.map(i64::from) {
        None => PgState::Foreign,
        Some(found) if found > known => PgState::TooNew { found, known },
        Some(_) => PgState::Log,
    })
}

/// Tworzy log w pustej bazie, w jednej transakcji. Blokada sprawia, że druga kopia programu
/// czeka i widzi gotowy log (D4).
pub(crate) async fn create(config: &PgConfig, log_id: uuid::Uuid, created_at: &str) -> Result<()> {
    let mut conn = config.connect().await?;
    limit(async {
        let mut tx = conn.begin().await?;
        sqlx::raw_sql("SET LOCAL lock_timeout = '25s'").execute(&mut *tx).await?;
        sqlx::query("SELECT pg_advisory_xact_lock($1)").bind(SCHEMA_LOCK).execute(&mut *tx).await?;
        match state(&mut tx, &config.schema).await? {
            PgState::Empty => {}
            PgState::Log | PgState::TooNew { .. } => return Err(Error::LogInDatabase),
            PgState::Foreign => return Err(Error::ForeignDatabase),
        }
        for m in POSTGRES_MIGRATIONS {
            sqlx::raw_sql(m.sql).execute(&mut *tx).await?;
        }
        sqlx::query("INSERT INTO schema_meta (id, version) VALUES (1, $1)").bind(known_version()).execute(&mut *tx).await?;
        sqlx::query("INSERT INTO log_meta (id, log_id, backend, created_at) VALUES (1, $1, 'postgres', $2::text::timestamptz)")
            .bind(log_id)
            .bind(created_at)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    })
    .await
}

/// Sprawdza, czy baza jest logiem, stosuje brakujące migracje i zwraca identyfikator
/// i czas utworzenia logu.
pub(crate) async fn open(config: &PgConfig) -> Result<(uuid::Uuid, String)> {
    let mut conn = config.connect().await?;
    limit(async {
        match state(&mut conn, &config.schema).await? {
            PgState::Log => {}
            PgState::TooNew { found, known } => return Err(Error::SchemaTooNew { found, known }),
            PgState::Empty => return Err(Error::EmptyDatabase),
            PgState::Foreign => return Err(Error::ForeignDatabase),
        }
        migrate(&mut conn).await?;
        let row: Option<(uuid::Uuid, i64)> =
            sqlx::query_as("SELECT log_id, floor(extract(epoch FROM created_at))::bigint FROM log_meta WHERE id = 1 AND backend = 'postgres'")
                .fetch_optional(&mut conn)
                .await?;
        let (id, created) = row.ok_or(Error::ForeignDatabase)?;
        Ok((id, crate::time::format_utc(created)))
    })
    .await
}

/// Brakujące migracje w jednej transakcji. Bez nich nic nie zapisuje, więc log otworzy też
/// konto tylko do odczytu.
async fn migrate(conn: &mut PgConnection) -> Result<()> {
    let version = async |conn: &mut PgConnection| -> Result<i64> {
        Ok(i64::from(sqlx::query_scalar::<_, i32>("SELECT version FROM schema_meta WHERE id = 1").fetch_one(conn).await?))
    };
    if version(conn).await? >= known_version() {
        return Ok(());
    }
    let mut tx = conn.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock($1)").bind(SCHEMA_LOCK).execute(&mut *tx).await?;
    let current = version(&mut tx).await?;
    for m in POSTGRES_MIGRATIONS.iter().filter(|m| m.version > current) {
        sqlx::raw_sql(m.sql).execute(&mut *tx).await?;
    }
    sqlx::query("UPDATE schema_meta SET version = $1 WHERE id = 1").bind(known_version()).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(())
}

/// Działanie z limitem [`STEP_LIMIT`] i podziałem błędów.
async fn limit<T>(f: impl Future<Output = Result<T>>) -> Result<T> {
    match tokio::time::timeout(STEP_LIMIT, f).await {
        Ok(r) => r.map_err(|e| if let Error::Db(e) = e { classify(e) } else { e }),
        Err(_) => Err(Error::ConnectionLost(NO_ANSWER.to_owned())),
    }
}

/// Błąd PostgreSQL z podziałem według tego, co może zrobić użytkownik (D6).
pub(crate) fn classify(e: sqlx::Error) -> Error {
    use sqlx::Error as E;
    match e {
        E::Database(db) => {
            let code = db.code().map(|c| c.into_owned()).unwrap_or_default();
            let message = db.message().to_owned();
            match (code.as_str(), code.get(..2).unwrap_or_default()) {
                (_, "28") => Error::LoginRejected(message),
                ("3D000", _) => Error::NoDatabase(message),
                ("42501" | "25006", _) => Error::NoPermission(message),
                ("55P03", _) => Error::DatabaseBusy,
                // Zerwane połączenie, brak zasobów serwera, zamykany serwer.
                (_, "08" | "53" | "57") => Error::ConnectionLost(message),
                _ => Error::Db(E::Database(db)),
            }
        }
        // rustls zgłasza niezaufany certyfikat jako błąd danych gniazda.
        E::Io(io) if io.kind() == std::io::ErrorKind::InvalidData => Error::Tls(io.to_string()),
        E::Tls(e) => Error::Tls(e.to_string()),
        E::Io(io) => Error::ConnectionLost(io.to_string()),
        E::PoolTimedOut => Error::ConnectionLost(NO_ANSWER.to_owned()),
        E::PoolClosed | E::WorkerCrashed | E::BeginFailed => Error::ConnectionLost(e.to_string()),
        other => Error::Db(other),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_bez_hasla() {
        let c = PgConfig::new("db.local", 5432, "log", "op1", "tajne-haslo", PgTls::Verify);
        let text = format!("{c:?} {c:#?}");
        assert!(text.contains("db.local") && text.contains("op1") && !text.contains("tajne"), "{text}");
    }
}
