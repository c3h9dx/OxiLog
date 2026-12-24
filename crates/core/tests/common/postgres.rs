//! Serwer PostgreSQL w testach (add-postgres-backend D11).
//!
//! `OXILOG_TEST_POSTGRES=postgres://użytkownik:hasło@serwer:port/baza?tls=off|encrypt` wskazuje
//! bazę, w której konto może tworzyć schematy. Każdy test pracuje w osobnym schemacie, który
//! znika po teście, więc testy nie widzą swoich danych.

use std::cell::RefCell;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use oxilog_core::{PgConfig, PgTls};
use sqlx::postgres::{PgConnectOptions, PgSslMode};
use sqlx::{AssertSqlSafe, Connection, PgConnection};

/// Połączenie z serwerem testowym albo `None`, gdy nie ma zmiennej.
pub fn server() -> Option<PgConfig> {
    let url = std::env::var("OXILOG_TEST_POSTGRES").ok()?;
    let parse = || {
        let (account, rest) = url.strip_prefix("postgres://")?.rsplit_once('@')?;
        let (user, password) = account.split_once(':')?;
        let (address, database) = rest.split_once('/')?;
        let (host, port) = address.split_once(':').unwrap_or((address, "5432"));
        let (database, tls) = database.split_once("?tls=").unwrap_or((database, "off"));
        let tls = if tls == "encrypt" { PgTls::Encrypt } else { PgTls::Off };
        Some(PgConfig::new(host, port.parse().ok()?, database, user, password, tls))
    };
    Some(parse().expect("OXILOG_TEST_POSTGRES: postgres://użytkownik:hasło@serwer:port/baza?tls=off|encrypt"))
}

/// Połączenie testu poza programem.
pub async fn connect(c: &PgConfig) -> PgConnection {
    let options = PgConnectOptions::new_without_pgpass()
        .host(&c.host)
        .port(c.port)
        .database(&c.database)
        .username(&c.user)
        .password(&c.password)
        .ssl_mode(if c.tls == PgTls::Off { PgSslMode::Disable } else { PgSslMode::Require })
        .options([("search_path", c.schema.as_str())]);
    PgConnection::connect_with(&options).await.expect("serwer testowy PostgreSQL")
}

pub async fn sql(c: &PgConfig, text: &str) {
    sqlx::raw_sql(AssertSqlSafe(text.to_owned())).execute(&mut connect(c).await).await.unwrap();
}

/// Schematy testu, usuwane na końcu jego wątku.
struct Schemas(Vec<PgConfig>);

impl Drop for Schemas {
    fn drop(&mut self) {
        let list = std::mem::take(&mut self.0);
        let _ = std::thread::spawn(move || {
            tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(async {
                for c in list {
                    sql(&c, &format!("DROP SCHEMA {} CASCADE", c.schema)).await;
                }
            });
        })
        .join();
    }
}

thread_local!(static SCHEMAS: RefCell<Schemas> = const { RefCell::new(Schemas(Vec::new())) });

/// Pusta baza dla testu.
pub async fn empty() -> Option<PgConfig> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let mut c = server()?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    c.schema = format!("oxilog_test_{now}_{}_{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
    sql(&c, &format!("CREATE SCHEMA {}", c.schema)).await;
    SCHEMAS.with_borrow_mut(|s| s.0.push(c.clone()));
    Some(c)
}
