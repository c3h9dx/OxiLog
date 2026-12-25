//! Log: plik bazy z metadanymi i schematem (log-storage).

use std::path::{Path, PathBuf};

use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::db::{connect_sqlite_file, connect_sqlite_memory};
use crate::error::{Error, Result};
use crate::migrate::{current_version, migrate};
use crate::model::new_id;
use crate::pg::{self, PgConfig};
use crate::store::{SharedStore, SqliteStore, Store};
use crate::time::now_utc;

/// Backend logu, wybierany przy tworzeniu i stały przez cały czas życia logu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum Backend {
    /// Log samodzielny w pliku SQLite.
    #[default]
    Sqlite,
    /// Log w bazie PostgreSQL na serwerze.
    Postgres,
}

impl Backend {
    pub fn as_str(self) -> &'static str {
        match self {
            Backend::Sqlite => "sqlite",
            Backend::Postgres => "postgres",
        }
    }


    fn parse(s: &str) -> Result<Self> {
        match s {
            "sqlite" => Ok(Backend::Sqlite),
            "postgres" => Ok(Backend::Postgres),
            other => Err(Error::Corrupt(format!("unknown backend {other}"))),
        }
    }
}

/// Metadane logu. Backend jest tylko do odczytu: nie ma API do jego zmiany,
/// a w bazie pilnuje tego trigger `log_meta_backend_readonly`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogInfo {
    pub log_id: Uuid,
    pub backend: Backend,
    pub created_at: String,
    pub location: LogLocation,
}

/// Miejsce logu (add-postgres-backend D4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogLocation {
    File(PathBuf),
    /// Baza na serwerze; bez hasła.
    Postgres { host: String, port: u16, database: String, user: String },
    /// Log w pamięci (testy).
    Memory,
}

impl LogLocation {
    /// Plik logu; `None`, gdy log nie jest w pliku.
    pub fn file(&self) -> Option<&Path> {
        match self {
            LogLocation::File(path) => Some(path),
            _ => None,
        }
    }

    /// Krótka nazwa logu: nazwa pliku albo bazy; pusta dla logu w pamięci.
    pub fn name(&self) -> String {
        match self {
            LogLocation::File(path) => path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            LogLocation::Postgres { database, .. } => database.clone(),
            LogLocation::Memory => String::new(),
        }
    }

    /// Początek nazwy plików eksportu: nazwa pliku bez rozszerzenia albo nazwa bazy.
    pub fn stem(&self) -> Option<String> {
        match self {
            LogLocation::File(path) => path.file_stem().map(|s| s.to_string_lossy().into_owned()),
            // Nazwa bazy może mieć znaki, których nie przyjmie system plików.
            LogLocation::Postgres { database, .. } => {
                Some(database.replace(|c: char| c.is_control() || "/\\:*?\"<>|".contains(c), "_"))
            }
            LogLocation::Memory => None,
        }
    }
}

impl std::fmt::Display for LogLocation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LogLocation::File(path) => path.display().fmt(f),
            LogLocation::Postgres { host, port, database, .. } => write!(f, "{database} ({host}:{port})"),
            LogLocation::Memory => Ok(()),
        }
    }
}

/// Otwarty log.
#[derive(Debug, Clone)]
pub struct Log {
    store: Store,
    info: LogInfo,
}

impl Log {
    /// Tworzy nowy log SQLite w pliku `path` i otwiera go. Istniejący plik nie jest nadpisywany.
    pub async fn create_sqlite(path: &Path) -> Result<Log> {
        if path.exists() {
            return Err(Error::LogExists(path.to_owned()));
        }
        let pool = connect_sqlite_file(path, true).await?;
        Self::init(pool, LogLocation::File(path.to_owned())).await
    }

    /// Otwiera istniejący log SQLite, w razie potrzeby migrując jego schemat.
    pub async fn open_sqlite(path: &Path) -> Result<Log> {
        if !path.is_file() {
            return Err(Error::LogNotFound(path.to_owned()));
        }
        let pool = connect_sqlite_file(path, false).await?;
        // Plik bez schematu logu (np. pusta albo obca baza) nie jest logiem;
        // nie zakładamy w nim schematu przy otwieraniu.
        if current_version(&mut *pool.acquire().await?).await? == 0 {
            return Err(Error::NotALog);
        }
        // Kopia ma bufor QSO, którego zwykły log by nie pokazał ani nie wysłał.
        let copy: Option<String> = sqlx::query_scalar("SELECT backend FROM log_meta WHERE id = 1").fetch_optional(&pool).await?;
        if copy.as_deref() == Some(Backend::Postgres.as_str()) {
            return Err(Error::LocalCopy);
        }
        migrate(&pool).await?;
        let info = read_info(&pool, LogLocation::File(path.to_owned())).await?;
        Ok(Log { store: Store::Sqlite(SqliteStore::new(pool)), info })
    }

    /// Tworzy log w pustej bazie PostgreSQL i otwiera go (add-postgres-backend D4). Lokalne
    /// kopie logów są w katalogu `copies` (add-postgres-sync D3).
    pub async fn create_postgres(config: &PgConfig, copies: &Path) -> Result<Log> {
        let (id, created_at) = (new_id(), now_utc());
        pg::create(config, id, &created_at).await?;
        let store = SharedStore::online(config, copies, id, &created_at).await?;
        Ok(Self::postgres(config, store, id, created_at))
    }

    /// Otwiera istniejący log PostgreSQL, w razie potrzeby migrując jego schemat. Gdy serwer jest
    /// niedostępny, a jest kopia logu `known`, otwiera ją offline (add-postgres-sync D9).
    pub async fn open_postgres(config: &PgConfig, copies: &Path, known: Option<Uuid>) -> Result<Log> {
        let online = async {
            let (id, created_at) = pg::open(config).await?;
            let store = SharedStore::online(config, copies, id, &created_at).await?;
            Ok(Self::postgres(config, store, id, created_at))
        };
        match (online.await, known) {
            (Err(Error::ConnectionLost(reason)), Some(id)) => match SharedStore::offline(config, copies, id, &reason).await? {
                Some((store, created_at)) => Ok(Self::postgres(config, store, id, created_at)),
                None => Err(Error::ConnectionLost(reason)),
            },
            (r, _) => r,
        }
    }

    fn postgres(config: &PgConfig, store: SharedStore, log_id: Uuid, created_at: String) -> Log {
        let location = LogLocation::Postgres {
            host: config.host.clone(),
            port: config.port,
            database: config.database.clone(),
            user: config.user.clone(),
        };
        Log { store: Store::Postgres(store), info: LogInfo { log_id, backend: Backend::Postgres, created_at, location } }
    }

    /// Nowy log w pamięci, do testów.
    pub async fn create_in_memory() -> Result<Log> {
        Self::init(connect_sqlite_memory().await?, LogLocation::Memory).await
    }

    async fn init(pool: SqlitePool, location: LogLocation) -> Result<Log> {
        migrate(&pool).await?;
        let info = LogInfo { log_id: new_id(), backend: Backend::Sqlite, created_at: now_utc(), location };
        sqlx::query("INSERT INTO log_meta (id, log_id, backend, created_at) VALUES (1, ?, ?, ?)")
            .bind(info.log_id.to_string())
            .bind(info.backend.as_str())
            .bind(info.created_at.clone())
            .execute(&pool)
            .await?;
        Ok(Log { store: Store::Sqlite(SqliteStore::new(pool)), info })
    }

    pub fn info(&self) -> &LogInfo {
        &self.info
    }

    pub fn store(&self) -> &Store {
        &self.store
    }

    /// Zamyka połączenia z bazą.
    pub async fn close(self) {
        self.store.close().await;
    }
}

async fn read_info(pool: &SqlitePool, location: LogLocation) -> Result<LogInfo> {
    let row = sqlx::query("SELECT log_id, backend, created_at FROM log_meta WHERE id = 1")
        .fetch_optional(pool)
        .await?
        .ok_or(Error::NotALog)?;
    let id: String = row.try_get("log_id")?;
    Ok(LogInfo {
        log_id: Uuid::parse_str(&id).map_err(|_| Error::Corrupt(format!("invalid log id {id}")))?,
        backend: Backend::parse(row.try_get("backend")?)?,
        created_at: row.try_get("created_at")?,
        location,
    })
}
