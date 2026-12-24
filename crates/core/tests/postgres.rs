//! Scenariusze logu PostgreSQL (add-postgres-backend). Bez `OXILOG_TEST_POSTGRES` testy
//! z serwerem są pomijane.

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::{Duration, Instant};

use common::postgres::{connect, empty, sql};
use common::*;
use oxilog_core::{Backend, Error, ImportProfile, Log, LogLocation, Logbook, PgConfig, PgState, PgTls, QsoEdit, pg, sync::SyncOutcome};
use sqlx::{AssertSqlSafe, Row};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// Baza testu albo koniec testu z komunikatem.
macro_rules! database {
    () => {
        match empty().await {
            Some(c) => c,
            None => {
                eprintln!("pominięty: brak OXILOG_TEST_POSTGRES");
                return;
            }
        }
    };
}

async fn tables(c: &PgConfig) -> i64 {
    let row = sqlx::query("SELECT COUNT(*) FROM information_schema.tables WHERE table_schema = $1").bind(&c.schema).fetch_one(&mut connect(c).await).await;
    row.unwrap().get(0)
}

/// Sesja na logu z aktywnym profilem „Dom”, utworzonym przy pierwszym otwarciu.
async fn session(log: Log) -> Logbook {
    let mut lb = Logbook::new(log, false);
    let id = match lb.profiles().await.unwrap().first() {
        Some(p) => p.id,
        None => profile(&lb, "Dom", &[("station_call", "SP9XYZ")]).await.id,
    };
    lb.set_active_profile(id).await.unwrap();
    lb
}

// ---- Schemat (2.3) ----

/// Oba schematy różnią się tylko typami i wyzwalaczem, więc mają te same tabele, kolumny,
/// ich kolejność, ograniczenia, indeksy i widok.
#[test]
fn schemat_taki_sam_jak_w_sqlite() {
    let lines = |sql: &str| -> Vec<String> {
        let start = sql.find("CREATE TABLE").unwrap();
        let (before, rest) = match sql.find("CREATE FUNCTION").or_else(|| sql.find("CREATE TRIGGER")) {
            Some(i) => (&sql[start..i], &sql[i..]),
            None => (&sql[start..], ""),
        };
        let rest = rest.find("CREATE TABLE").map_or("", |i| &rest[i..]);
        let text = format!("{before}{rest}")
            .replace("locked BOOLEAN NOT NULL DEFAULT FALSE", "locked INTEGER NOT NULL DEFAULT 0 CHECK (locked IN (0, 1))")
            .replace(") STRICT;", ");")
            .replace("TIMESTAMPTZ", "TEXT")
            .replace("UUID", "TEXT")
            .replace("BIGINT", "INTEGER")
            .replace("DOUBLE PRECISION", "REAL");
        let lines = text.lines().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "));
        lines.filter(|l| !l.is_empty() && !l.starts_with("--")).collect()
    };
    let (sqlite, postgres) = (oxilog_core::migrate::SQLITE_MIGRATIONS, oxilog_core::migrate::POSTGRES_MIGRATIONS);
    assert_eq!(sqlite.iter().map(|m| m.version).collect::<Vec<_>>(), postgres.iter().map(|m| m.version).collect::<Vec<_>>());
    for (s, p) in sqlite.iter().zip(postgres) {
        assert_eq!(lines(p.sql), lines(s.sql));
    }
}

#[tokio::test]
async fn ograniczenia_i_niezmienny_backend() {
    let c = database!();
    Log::create_postgres(&c).await.unwrap();
    let mut conn = connect(&c).await;
    let mut run = async |q: &str| sqlx::raw_sql(AssertSqlSafe(q.to_owned())).execute(&mut conn).await.map_err(|e| e.to_string());
    let err = run("UPDATE log_meta SET backend = 'sqlite'").await.unwrap_err();
    assert!(err.contains("backend"), "{err}");
    let id = uuid::Uuid::now_v7();
    run(&format!("INSERT INTO qso (id, call, qso_time, band, mode) VALUES ('{id}', 'DL1ABC', '2026-12-24T12:00:00Z', '20M', 'CW')")).await.unwrap();
    for bad in ["band = '11M'", "band = '20m'", "cont = 'XX'", "qsl_sent = 'X'", "lotw_qsl_rcvd = NULL", "dxcc = 1000", "cqz = 41", "ituz = 0", "stx = -1", "freq_hz = 0", "freq_hz = 'abc'"] {
        assert!(run(&format!("UPDATE qso SET {bad}")).await.is_err(), "{bad}");
    }
    for good in ["band = NULL, freq_hz = 10489550000", "cont = 'EU'", "dxcc = 999", "cqz = 40"] {
        run(&format!("UPDATE qso SET {good}")).await.unwrap();
    }
}

// ---- Tworzenie i otwieranie (2.4) ----

#[tokio::test]
async fn utworzenie_sprawdzenie_i_otwarcie_logu() {
    let c = database!();
    assert_eq!(pg::probe(&c).await.unwrap(), PgState::Empty);
    assert_eq!(tables(&c).await, 0, "sprawdzenie niczego nie zmienia");
    assert!(matches!(Log::open_postgres(&c).await, Err(Error::EmptyDatabase)));
    assert_eq!(tables(&c).await, 0);

    let mut lb = Logbook::new(Log::create_postgres(&c).await.unwrap(), false);
    let info = lb.info().clone();
    assert_eq!(info.backend, Backend::Postgres);
    assert!(matches!(&info.location, LogLocation::Postgres { host, database, .. } if *host == c.host && *database == c.database));
    assert!(lb.qsos().await.unwrap().is_empty() && lb.profiles().await.unwrap().is_empty());
    let p = profile(&lb, "Dom", &[("station_call", "SP9XYZ"), ("my_grid", "KN09AB")]).await;
    lb.set_active_profile(p.id).await.unwrap();
    save(&lb, "DL1ABC").await;
    let before = lb.qsos().await.unwrap();
    lb.close().await;

    // Tworzenie w bazie z logiem nie zmienia logu.
    assert!(matches!(Log::create_postgres(&c).await, Err(Error::LogInDatabase)));
    assert_eq!(pg::probe(&c).await.unwrap(), PgState::Log);
    let lb = Logbook::new(Log::open_postgres(&c).await.unwrap(), false);
    assert_eq!(lb.info(), &info);
    assert_eq!(lb.qsos().await.unwrap(), before);
    lb.close().await;

    sql(&c, "UPDATE schema_meta SET version = 999").await;
    let known = oxilog_core::migrate::known_version();
    assert_eq!(pg::probe(&c).await.unwrap(), PgState::TooNew { found: 999, known });
    assert!(matches!(Log::open_postgres(&c).await, Err(Error::SchemaTooNew { found: 999, .. })));
}

#[tokio::test]
async fn obca_baza() {
    let c = database!();
    sql(&c, "CREATE TABLE cudza (id INTEGER)").await;
    assert_eq!(pg::probe(&c).await.unwrap(), PgState::Foreign);
    assert!(matches!(Log::create_postgres(&c).await, Err(Error::ForeignDatabase)));
    assert!(matches!(Log::open_postgres(&c).await, Err(Error::ForeignDatabase)));
    assert_eq!(tables(&c).await, 1);
}

#[tokio::test]
async fn dwie_kopie_tworza_log_jednoczesnie() {
    let c = database!();
    let (a, b) = tokio::join!(Log::create_postgres(&c), Log::create_postgres(&c));
    let (ok, err): (Vec<_>, Vec<_>) = [a, b].into_iter().partition(Result::is_ok);
    assert_eq!(ok.len(), 1);
    assert!(matches!(err[0], Err(Error::LogInDatabase)), "{err:?}");
}

// ---- Zgodność z SQLite i praca kilku kopii (3.4, 4.4) ----

const ADIF: &str = "<EOH>
<CALL:6>DL1ABC<QSO_DATE:8>20261201<TIME_ON:6>120000<BAND:3>20m<FREQ:6>14.025<MODE:2>CW<STATION_CALLSIGN:6>SP9XYZ<MY_GRIDSQUARE:6>KN09AB<NAME:6>Jürgen<TX_PWR:4>99.5<APP_TEST:3>abc<EOR>
<CALL:5>K1ABC<QSO_DATE:8>20261201<TIME_ON:6>115959<BAND:3>40m<MODE:3>SSB<STATION_CALLSIGN:8>SP9XYZ/P<DXCC:3>291<STATE:2>MA<QSL_SENT:1>Q<EOR>
<CALL:6>JA1ABC<QSO_DATE:8>20261201<TIME_ON:6>120000<BAND:4>13cm<BAND_RX:3>3cm<FREQ:11>2400.050000<FREQ_RX:12>10489.550000<PROP_MODE:3>SAT<SAT_NAME:5>QO-100<MODE:3>FT8<STATION_CALLSIGN:6>SP9XYZ<LOTW_QSL_RCVD:1>Y<LOTW_QSLRDATE:8>20261202<EOR>
";

#[tokio::test]
async fn ten_sam_plik_adif_i_synchronizacja() {
    let c = database!();
    let adif = oxilog_core::adif::parse(ADIF.as_bytes()).unwrap();
    let mut results = Vec::new();
    for log in [Log::create_in_memory().await.unwrap(), Log::create_postgres(&c).await.unwrap()] {
        let master = Logbook::new(log, false);
        assert_eq!(master.import_adif(&adif, ImportProfile::Auto, None).await.unwrap().imported, 3);
        assert_eq!(master.import_adif(&adif, ImportProfile::Auto, None).await.unwrap().duplicates.len(), 3);
        // Synchronizacja z logiem terenowym w SQLite.
        let slave = Logbook::new(Log::create_in_memory().await.unwrap(), false);
        let field = ADIF.replace("DL1ABC", "OK1ABC").replace("20261201", "20261203");
        slave.import_adif(&oxilog_core::adif::parse(field.as_bytes()).unwrap(), ImportProfile::Auto, None).await.unwrap();
        let data = slave.snapshot().await.unwrap();
        let questions = match master.sync_import(&data, &[]).await.unwrap() {
            SyncOutcome::NeedsApproval(q) => q,
            SyncOutcome::Done(_) => Vec::new(),
        };
        if !questions.is_empty() {
            assert!(matches!(master.sync_import(&data, &questions).await.unwrap(), SyncOutcome::Done(_)));
        }
        let path = std::env::temp_dir().join(format!("oxilog-test-{}.adi", uuid::Uuid::now_v7()));
        master.export_adif_file(None, &path, None).await.unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        results.push(text[text.to_uppercase().find("<EOH>").unwrap()..].to_owned());
    }
    assert!(results[0].contains("Jürgen") && results[0].contains("OK1ABC"));
    assert_eq!(results[0], results[1]);
}

#[tokio::test]
async fn rownoczesne_importy_nie_powielaja_profili() {
    let c = database!();
    let a = Logbook::new(Log::create_postgres(&c).await.unwrap(), false);
    let b = Logbook::new(Log::open_postgres(&c).await.unwrap(), false);
    let parse = |t: &str| oxilog_core::adif::parse(t.as_bytes()).unwrap();
    let (first, second) = (parse(ADIF), parse(&ADIF.replace("20261201", "20261210")));
    let (x, y) = tokio::join!(a.import_adif(&first, ImportProfile::Auto, None), b.import_adif(&second, ImportProfile::Auto, None));
    assert_eq!(x.unwrap().imported + y.unwrap().imported, 6);
    assert_eq!(a.profiles().await.unwrap().len(), 3, "plik ma trzy różne stacje");
}

#[tokio::test]
async fn dwie_kopie_na_jednym_logu() {
    let c = database!();
    let a = session(Log::create_postgres(&c).await.unwrap()).await;
    let b = session(Log::open_postgres(&c).await.unwrap()).await;
    let (x, y) = tokio::join!(a.save_qso(qso("DL1ABC")), b.save_qso(qso("DL2ABC")));
    let ids = [x.unwrap().id, y.unwrap().id];
    b.close().await;
    let b = session(Log::open_postgres(&c).await.unwrap()).await;
    let seen: Vec<_> = b.qsos().await.unwrap().iter().map(|q| q.id).collect();
    assert!(seen.len() == 2 && ids.iter().all(|id| seen.contains(id)));
}

// ---- Połączenie i błędy (4.1–4.3) ----

const PASS: u8 = 0;
/// Nic nie przechodzi, połączenia zostają otwarte.
const HANG: u8 = 1;
/// Nowe połączenia są od razu zamykane, a trwające zrywane.
const CUT: u8 = 2;
/// Pierwsza odpowiedź na zatwierdzony zapis QSO ginie razem z połączeniem, potem [`PASS`].
const LOSE_REPLY: u8 = 3;
/// Jak wyżej, potem [`CUT`].
const LOSE_REPLY_AND_CUT: u8 = 4;

/// Pośrednictwo TCP między programem a serwerem.
struct Proxy {
    config: PgConfig,
    mode: Arc<AtomicU8>,
}

impl Proxy {
    async fn new(c: &PgConfig) -> Proxy {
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

    fn set(&self, mode: u8) {
        self.mode.store(mode, Ordering::SeqCst);
    }
}

async fn relay(mut client: TcpStream, target: (String, u16), mode: Arc<AtomicU8>) {
    let mut server = TcpStream::connect(target).await.unwrap();
    let (mut from_client, mut from_server) = (vec![0; 65536], vec![0; 65536]);
    let mut insert_sent = false;
    let mut tick = tokio::time::interval(Duration::from_millis(20));
    loop {
        let m = mode.load(Ordering::SeqCst);
        if m == CUT {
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
                insert_sent |= from_server[..n].windows(11).any(|w| w == b"INSERT 0 1\0");
                if insert_sent && m >= LOSE_REPLY {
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

#[tokio::test]
async fn zerwane_polaczenie_i_powrot_sieci() {
    let c = database!();
    Log::create_postgres(&c).await.unwrap();
    let proxy = Proxy::new(&c).await;
    let log = Log::open_postgres(&proxy.config).await.unwrap();
    let lb = session(log.clone()).await;
    let q = save(&lb, "DL1ABC").await;
    assert_eq!(log.store().take_events(), []);

    proxy.set(CUT);
    let edit = || QsoEdit { name: Some("Hans".into()), ..q.to_edit() };
    for _ in 0..2 {
        assert!(matches!(lb.edit_qso(q.id, edit()).await, Err(Error::ConnectionLost(_))));
    }
    // Nic nie wyszło z programu, więc wynik zapisu jest pewny.
    let r = lb.save_qso(qso("DL2ABC")).await;
    assert!(matches!(r, Err(Error::ConnectionLost(_))), "{r:?}");
    let events = log.store().take_events();
    assert!(matches!(&events[..], [oxilog_core::store::ConnectionEvent::Lost(_)]), "jeden wpis na przerwę: {events:?}");

    proxy.set(PASS);
    assert_eq!(lb.edit_qso(q.id, edit()).await.unwrap().name.as_deref(), Some("Hans"));
    assert_eq!(log.store().take_events(), [oxilog_core::store::ConnectionEvent::Restored]);
    assert_eq!(lb.qsos().await.unwrap().len(), 1);
}

#[tokio::test]
async fn serwer_przestaje_odpowiadac() {
    let c = database!();
    Log::create_postgres(&c).await.unwrap();
    let proxy = Proxy::new(&c).await;
    let lb = session(Log::open_postgres(&proxy.config).await.unwrap()).await;
    let q = save(&lb, "DL1ABC").await;
    proxy.set(HANG);
    let start = Instant::now();
    assert!(lb.save_qso(qso("DL2ABC")).await.is_err());
    assert!(start.elapsed() < Duration::from_secs(10), "{:?}", start.elapsed());
    let start = Instant::now();
    assert!(matches!(lb.delete_qso(q.id).await, Err(Error::ConnectionLost(_))));
    assert!(start.elapsed() < Duration::from_secs(10), "{:?}", start.elapsed());
    let start = Instant::now();
    assert!(matches!(pg::probe(&proxy.config).await, Err(Error::ConnectionLost(_))));
    assert!(start.elapsed() < Duration::from_millis(5500), "{:?}", start.elapsed());
    proxy.set(PASS);
    assert_eq!(save(&lb, "DL3ABC").await.call, "DL3ABC");
}

#[tokio::test]
async fn zgubiona_odpowiedz_nie_tworzy_drugiego_qso() {
    let c = database!();
    Log::create_postgres(&c).await.unwrap();
    let proxy = Proxy::new(&c).await;
    let lb = session(Log::open_postgres(&proxy.config).await.unwrap()).await;
    lb.qsos().await.unwrap();
    proxy.set(LOSE_REPLY);
    let q = lb.save_qso(qso("DL1ABC")).await.unwrap();
    assert_eq!(proxy.mode.load(Ordering::SeqCst), PASS, "odpowiedź zginęła");
    assert_eq!(lb.qsos().await.unwrap().iter().map(|q| q.id).collect::<Vec<_>>(), [q.id]);

    proxy.set(LOSE_REPLY_AND_CUT);
    let r = lb.save_qso(qso("DL2ABC")).await;
    assert!(matches!(r, Err(Error::SaveUnknown)), "{r:?}");
    proxy.set(PASS);
    let calls: Vec<String> = lb.qsos().await.unwrap().into_iter().map(|q| q.call).collect();
    assert_eq!(calls, ["DL1ABC", "DL2ABC"], "komunikat słusznie ostrzega: QSO jest w logu");
}

#[tokio::test]
async fn odrzucone_logowanie_i_brak_bazy() {
    let c = database!();
    let bad = PgConfig { password: "nie-to-haslo".into(), ..c.clone() };
    let err = pg::probe(&bad).await.unwrap_err();
    assert!(matches!(err, Error::LoginRejected(_)), "{err:?}");
    assert!(!format!("{err} {err:?}").contains("nie-to-haslo"));
    let r = pg::probe(&PgConfig { database: "oxilog_nie_ma_takiej".into(), ..c.clone() }).await;
    assert!(matches!(r, Err(Error::NoDatabase(_) | Error::LoginRejected(_))), "{r:?}");
    // Port bez serwera.
    let port = TcpListener::bind("127.0.0.1:0").await.unwrap().local_addr().unwrap().port();
    let r = pg::probe(&PgConfig { host: "127.0.0.1".into(), port, ..c }).await;
    assert!(matches!(r, Err(Error::ConnectionLost(_))), "{r:?}");
}

/// Odebrane prawo zapisu, jak na koncie tylko do odczytu.
#[tokio::test]
async fn konto_tylko_do_odczytu() {
    let c = database!();
    Log::create_postgres(&c).await.unwrap();
    sql(&c, "REVOKE INSERT, UPDATE, DELETE ON qso FROM CURRENT_USER").await;
    let lb = session(Log::open_postgres(&c).await.unwrap()).await;
    let r = lb.save_qso(qso("DL1ABC")).await;
    assert!(matches!(r, Err(Error::NoPermission(_))), "{r:?}");
    assert!(lb.qsos().await.unwrap().is_empty(), "log działa dalej");
}

#[tokio::test]
async fn wlasny_certyfikat_serwera() {
    let c = database!();
    if c.tls == PgTls::Off {
        eprintln!("pominięty: serwer testowy bez szyfrowania (tls=encrypt)");
        return;
    }
    let mut conn = connect(&c).await;
    let ssl: bool = sqlx::query("SELECT ssl FROM pg_stat_ssl WHERE pid = pg_backend_pid()").fetch_one(&mut conn).await.unwrap().get(0);
    assert!(ssl);
    assert_eq!(pg::probe(&c).await.unwrap(), PgState::Empty);
    let r = pg::probe(&PgConfig { tls: PgTls::Verify, ..c }).await;
    assert!(matches!(r, Err(Error::Tls(_))), "{r:?}");
}

/// Serwer, który na prośbę o szyfrowanie odpowiada odmową. Hasło nie może do niego trafić.
#[tokio::test]
async fn serwer_bez_szyfrowania() {
    for tls in [PgTls::Verify, PgTls::Encrypt] {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = tokio::spawn(async move {
            let (mut s, _) = listener.accept().await.unwrap();
            let mut got = vec![0; 8];
            s.read_exact(&mut got).await.unwrap();
            s.write_all(b"N").await.unwrap();
            let _ = s.read_to_end(&mut got).await;
            got
        });
        let r = pg::probe(&PgConfig::new("127.0.0.1", port, "log", "op", "tajne", tls)).await;
        assert!(matches!(r, Err(Error::Tls(_))), "{r:?}");
        assert_eq!(server.await.unwrap().len(), 8, "tylko prośba o szyfrowanie");
    }
}
