//! Serwer PostgreSQL w testach (add-postgres-backend D11).
//!
//! `OXILOG_TEST_POSTGRES=postgres://użytkownik:hasło@serwer:port/baza?tls=off|encrypt` wskazuje
//! bazę, w której konto może tworzyć schematy. Każdy test pracuje w osobnym schemacie, który
//! znika po teście, więc testy nie widzą swoich danych.

use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, AtomicU32, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use oxilog_core::{PgConfig, PgTls};
use sqlx::postgres::{PgConnectOptions, PgSslMode};
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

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

/// Schematy i katalogi kopii testu, usuwane na końcu jego wątku.
struct Schemas(Vec<PgConfig>, Vec<PathBuf>);

impl Drop for Schemas {
    fn drop(&mut self) {
        for dir in &self.1 {
            let _ = std::fs::remove_dir_all(dir);
        }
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

thread_local!(static SCHEMAS: RefCell<Schemas> = const { RefCell::new(Schemas(Vec::new(), Vec::new())) });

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

/// Nowy katalog lokalnych kopii: osobny komputer.
pub fn copies() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("oxilog-copies-{}", uuid::Uuid::now_v7()));
    SCHEMAS.with_borrow_mut(|s| s.1.push(dir.clone()));
    dir
}

pub const PASS: u8 = 0;
/// Nic nie przechodzi, połączenia zostają otwarte.
pub const HANG: u8 = 1;
/// Nowe połączenia są od razu zamykane, a trwające zrywane.
pub const CUT: u8 = 2;
/// Pierwsza odpowiedź na zatwierdzony zapis QSO ginie razem z połączeniem, potem [`PASS`].
pub const LOSE_REPLY: u8 = 3;
/// Jak wyżej, potem [`CUT`].
pub const LOSE_REPLY_AND_CUT: u8 = 4;
/// Znika tylko połączenie z nasłuchem, potem [`PASS`].
pub const CUT_LISTENER: u8 = 5;
/// Od tej wartości: po tylu zatwierdzonych transakcjach ponad nią ginie odpowiedź na następną,
/// potem [`CUT`].
pub const CUT_AFTER_COMMITS: u8 = 100;

/// Pośrednictwo TCP między programem a serwerem.
pub struct Proxy {
    pub config: PgConfig,
    mode: Arc<AtomicU8>,
}

impl Proxy {
    pub async fn new(c: &PgConfig) -> Proxy {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let mode = Arc::new(AtomicU8::new(PASS));
        let mut config = c.clone();
        config.host = "127.0.0.1".into();
        config.port = listener.local_addr().unwrap().port();
        // Bez TLS pośrednictwo widzi, które polecenie przechodzi.
        config.tls = PgTls::Off;
        let (target, m) = ((c.host.clone(), c.port), Arc::clone(&mode));
        tokio::spawn(async move {
            while let Ok((client, _)) = listener.accept().await {
                if m.load(Ordering::SeqCst) != CUT {
                    tokio::spawn(relay(client, target.clone(), Arc::clone(&m)));
                }
            }
        });
        Proxy { config, mode }
    }

    pub fn set(&self, mode: u8) {
        self.mode.store(mode, Ordering::SeqCst);
    }
}

async fn relay(mut client: TcpStream, target: (String, u16), mode: Arc<AtomicU8>) {
    let mut server = TcpStream::connect(target).await.unwrap();
    let (mut from_client, mut from_server) = (vec![0; 65536], vec![0; 65536]);
    let (mut insert_sent, mut listening) = (false, false);
    let mut tick = tokio::time::interval(Duration::from_millis(20));
    loop {
        let m = mode.load(Ordering::SeqCst);
        if m == CUT {
            return;
        }
        if m == CUT_LISTENER && listening {
            mode.store(PASS, Ordering::SeqCst);
            return;
        }
        if m == HANG {
            tick.tick().await;
            continue;
        }
        tokio::select! {
            _ = tick.tick() => {}
            n = client.read(&mut from_client) => {
                let n = n.unwrap_or(0);
                if n == 0 || server.write_all(&from_client[..n]).await.is_err() { return; }
            }
            n = server.read(&mut from_server) => {
                let n = n.unwrap_or(0);
                if n == 0 { return; }
                // Znacznik wykonanego polecenia: `INSERT 0 1`.
                listening |= from_server[..n].windows(7).any(|w| w == b"LISTEN\0");
                insert_sent |= (LOSE_REPLY..=LOSE_REPLY_AND_CUT).contains(&m) && from_server[..n].windows(11).any(|w| w == b"INSERT 0 1\0");
                if m >= CUT_AFTER_COMMITS && from_server[..n].windows(7).any(|w| w == b"COMMIT\0") {
                    mode.store(if m == CUT_AFTER_COMMITS { CUT } else { m - 1 }, Ordering::SeqCst);
                    if m == CUT_AFTER_COMMITS { return; }
                }
                if insert_sent {
                    // Serwer zdążył zatwierdzić zapis, zanim połączenie zniknie.
                    tokio::time::sleep(Duration::from_millis(100)).await;
                    mode.store(if m == LOSE_REPLY { PASS } else { CUT }, Ordering::SeqCst);
                    return;
                }
                if client.write_all(&from_server[..n]).await.is_err() { return; }
            }
        }
    }
}

