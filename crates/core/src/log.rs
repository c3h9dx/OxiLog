//! Log: plik bazy z metadanymi i schematem (log-storage).

use std::path::{Path, PathBuf};

use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::db::{connect_sqlite_file, connect_sqlite_memory};
use crate::error::{Error, Result};
use crate::migrate::{current_version, migrate};
use crate::model::new_id;
use crate::store::SqliteStore;
use crate::time::now_utc;

/// Backend logu, wybierany przy tworzeniu i stały przez cały czas życia logu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    /// Log samodzielny w pliku SQLite.
    Sqlite,
    /// Log rozproszony w PostgreSQL (planowany w kolejnej zmianie).
    Postgres,
}

impl Backend {
    pub fn as_str(self) -> &'static str {
        match self {
            Backend::Sqlite => "sqlite",
            Backend::Postgres => "postgres",
        }
    }

    /// Nazwa backendu dla użytkownika.
    pub fn label(self) -> &'static str {
        match self {
            Backend::Sqlite => "SQLite (log samodzielny)",
            Backend::Postgres => "PostgreSQL (log rozproszony)",
        }
    }

    fn parse(s: &str) -> Result<Self> {
        match s {
            "sqlite" => Ok(Backend::Sqlite),
            "postgres" => Ok(Backend::Postgres),
            other => Err(Error::Corrupt(format!("nieznany backend {other}"))),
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
    /// Plik logu; `None` dla logu w pamięci (testy).
    pub path: Option<PathBuf>,
}

/// Otwarty log.
#[derive(Debug, Clone)]
pub struct Log {
    store: SqliteStore,
    info: LogInfo,
}

impl Log {
    /// Tworzy nowy log SQLite w pliku `path` i otwiera go. Istniejący plik nie jest nadpisywany.
    pub async fn create_sqlite(path: &Path) -> Result<Log> {
        if path.exists() {
            return Err(Error::LogExists(path.to_owned()));
        }
        let pool = connect_sqlite_file(path, true).await?;
        Self::init(pool, Some(path.to_owned())).await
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
        migrate(&pool).await?;
        let info = read_info(&pool, Some(path.to_owned())).await?;
        Ok(Log { store: SqliteStore::new(pool), info })
    }

    /// Nowy log w pamięci, do testów.
    pub async fn create_in_memory() -> Result<Log> {
        Self::init(connect_sqlite_memory().await?, None).await
    }

    async fn init(pool: SqlitePool, path: Option<PathBuf>) -> Result<Log> {
        migrate(&pool).await?;
        let info = LogInfo { log_id: new_id(), backend: Backend::Sqlite, created_at: now_utc(), path };
        sqlx::query("INSERT INTO log_meta (id, log_id, backend, created_at) VALUES (1, ?, ?, ?)")
            .bind(info.log_id.to_string())
            .bind(info.backend.as_str())
            .bind(info.created_at.clone())
            .execute(&pool)
            .await?;
        Ok(Log { store: SqliteStore::new(pool), info })
    }

    pub fn info(&self) -> &LogInfo {
        &self.info
    }

    pub fn store(&self) -> &SqliteStore {
        &self.store
    }

    /// Zamyka połączenia z bazą.
    pub async fn close(self) {
        self.store.pool().close().await;
    }
}

async fn read_info(pool: &SqlitePool, path: Option<PathBuf>) -> Result<LogInfo> {
    let row = sqlx::query("SELECT log_id, backend, created_at FROM log_meta WHERE id = 1")
        .fetch_optional(pool)
        .await?
        .ok_or(Error::NotALog)?;
    let id: String = row.try_get("log_id")?;
    Ok(LogInfo {
        log_id: Uuid::parse_str(&id).map_err(|_| Error::Corrupt(format!("niepoprawny identyfikator logu {id}")))?,
        backend: Backend::parse(row.try_get("backend")?)?,
        created_at: row.try_get("created_at")?,
        path,
    })
}
