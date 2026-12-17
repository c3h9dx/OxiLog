//! Otwieranie połączeń z bazą logu (design.md, D7).

use std::path::Path;
use std::str::FromStr;

use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};

use crate::error::Result;

/// Opcje połączenia SQLite wspólne dla wszystkich logów: sprawdzanie kluczy obcych
/// (SQLite domyślnie go nie robi) i tryb WAL.
fn sqlite_options(path: &Path, create: bool) -> SqliteConnectOptions {
    SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(create)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Wal)
}

/// Otwiera plik SQLite logu. Przy `create == false` brak pliku jest błędem.
pub async fn connect_sqlite_file(path: &Path, create: bool) -> Result<SqlitePool> {
    Ok(SqlitePoolOptions::new().connect_with(sqlite_options(path, create)).await?)
}

/// Baza SQLite w pamięci, do testów. Jedno stałe połączenie, bo każde połączenie
/// z `:memory:` widziałoby osobną, pustą bazę.
pub async fn connect_sqlite_memory() -> Result<SqlitePool> {
    let opts = SqliteConnectOptions::from_str("sqlite::memory:")?.foreign_keys(true);
    Ok(SqlitePoolOptions::new()
        .min_connections(1)
        .max_connections(1)
        .idle_timeout(None)
        .max_lifetime(None)
        .connect_with(opts)
        .await?)
}
