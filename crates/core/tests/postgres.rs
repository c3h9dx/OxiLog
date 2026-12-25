//! Scenariusze logu PostgreSQL (add-postgres-backend). Bez `OXILOG_TEST_POSTGRES` testy
//! z serwerem są pomijane.

mod common;

use common::postgres::{connect, copies, empty, sql};
use common::*;
use oxilog_core::{Backend, Error, ImportProfile, Log, LogLocation, Logbook, PgConfig, PgState, PgTls, pg, sync::SyncOutcome};
use sqlx::{AssertSqlSafe, Row};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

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
        // Powiadomienia o zmianach są tylko w PostgreSQL (add-postgres-sync D1).
        let sql = sql.split("-- Powiadomienia o zmianach").next().unwrap();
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
    Log::create_postgres(&c, &copies()).await.unwrap();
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
    assert!(matches!(Log::open_postgres(&c, &copies(), None).await, Err(Error::EmptyDatabase)));
    assert_eq!(tables(&c).await, 0);

    let mut lb = Logbook::new(Log::create_postgres(&c, &copies()).await.unwrap(), false);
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
    assert!(matches!(Log::create_postgres(&c, &copies()).await, Err(Error::LogInDatabase)));
    assert_eq!(pg::probe(&c).await.unwrap(), PgState::Log);
    let lb = Logbook::new(Log::open_postgres(&c, &copies(), None).await.unwrap(), false);
    assert_eq!(lb.info(), &info);
    assert_eq!(lb.qsos().await.unwrap(), before);
    lb.close().await;

    sql(&c, "UPDATE schema_meta SET version = 999").await;
    let known = oxilog_core::migrate::known_version();
    assert_eq!(pg::probe(&c).await.unwrap(), PgState::TooNew { found: 999, known });
    assert!(matches!(Log::open_postgres(&c, &copies(), None).await, Err(Error::SchemaTooNew { found: 999, .. })));
}

#[tokio::test]
async fn obca_baza() {
    let c = database!();
    sql(&c, "CREATE TABLE cudza (id INTEGER)").await;
    assert_eq!(pg::probe(&c).await.unwrap(), PgState::Foreign);
    assert!(matches!(Log::create_postgres(&c, &copies()).await, Err(Error::ForeignDatabase)));
    assert!(matches!(Log::open_postgres(&c, &copies(), None).await, Err(Error::ForeignDatabase)));
    assert_eq!(tables(&c).await, 1);
}

#[tokio::test]
async fn dwie_kopie_tworza_log_jednoczesnie() {
    let c = database!();
    let (first, second) = (copies(), copies());
    let (a, b) = tokio::join!(Log::create_postgres(&c, &first), Log::create_postgres(&c, &second));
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
    for log in [Log::create_in_memory().await.unwrap(), Log::create_postgres(&c, &copies()).await.unwrap()] {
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
    let a = Logbook::new(Log::create_postgres(&c, &copies()).await.unwrap(), false);
    let b = Logbook::new(Log::open_postgres(&c, &copies(), None).await.unwrap(), false);
    let parse = |t: &str| oxilog_core::adif::parse(t.as_bytes()).unwrap();
    let (first, second) = (parse(ADIF), parse(&ADIF.replace("20261201", "20261210")));
    let (x, y) = tokio::join!(a.import_adif(&first, ImportProfile::Auto, None), b.import_adif(&second, ImportProfile::Auto, None));
    assert_eq!(x.unwrap().imported + y.unwrap().imported, 6);
    assert_eq!(a.profiles().await.unwrap().len(), 3, "plik ma trzy różne stacje");
}

#[tokio::test]
async fn dwie_kopie_na_jednym_logu() {
    let c = database!();
    let a = session(Log::create_postgres(&c, &copies()).await.unwrap()).await;
    let b = session(Log::open_postgres(&c, &copies(), None).await.unwrap()).await;
    let (x, y) = tokio::join!(a.save_qso(qso("DL1ABC")), b.save_qso(qso("DL2ABC")));
    let ids = [x.unwrap().id, y.unwrap().id];
    b.close().await;
    let b = session(Log::open_postgres(&c, &copies(), None).await.unwrap()).await;
    let seen: Vec<_> = b.qsos().await.unwrap().iter().map(|q| q.id).collect();
    assert!(seen.len() == 2 && ids.iter().all(|id| seen.contains(id)));
}

// ---- Połączenie i błędy (4.1–4.3) ----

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
    Log::create_postgres(&c, &copies()).await.unwrap();
    sql(&c, "REVOKE INSERT, UPDATE, DELETE ON qso FROM CURRENT_USER").await;
    let lb = session(Log::open_postgres(&c, &copies(), None).await.unwrap()).await;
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
