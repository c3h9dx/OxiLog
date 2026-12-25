//! Zmiany na żywo i praca offline z logiem PostgreSQL (add-postgres-sync). Bez
//! `OXILOG_TEST_POSTGRES` testy są pomijane.

mod common;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use common::postgres::*;
use common::*;
use oxilog_core::model::{SentState, UploadService};
use oxilog_core::store::{OfflineReason, PendingState, StoreEvent, local_copy_path};
use oxilog_core::{Confirm, DeleteMode, Error, ImportProfile, Log, Logbook, PgConfig, QsoEdit, Reply, Request, Service};
use sqlx::Row;
use sqlx::postgres::PgListener;
use uuid::Uuid;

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

/// Najdłuższe dozwolone wykrycie przerwy i powrotu, z zapasem na serwer testowy.
const LIMIT: Duration = Duration::from_secs(25);

/// Log widziany przez jeden komputer, z siecią, którą można zerwać.
struct Station {
    config: PgConfig,
    proxy: Proxy,
    copies: PathBuf,
    log: Log,
    lb: Logbook,
}

impl Station {
    async fn open(c: &PgConfig) -> Station {
        let (proxy, copies) = (Proxy::new(c).await, copies());
        let log = Log::open_postgres(&proxy.config, &copies, None).await.unwrap();
        let mut s = Station { config: c.clone(), proxy, copies, lb: Logbook::new(log.clone(), false), log };
        s.activate("Dom").await;
        s
    }

    async fn activate(&mut self, name: &str) {
        let list = self.lb.profiles().await.unwrap();
        let id = match list.iter().find(|p| p.name == name) {
            Some(p) => p.id,
            None => profile(&self.lb, name, &[("station_call", "SP9XYZ"), ("my_grid", "KN09AB")]).await.id,
        };
        self.lb.set_active_profile(id).await.unwrap();
    }

    /// Zamknięcie i ponowne uruchomienie programu na tym samym komputerze.
    async fn restart(self) -> Station {
        let id = self.lb.info().log_id;
        let active = self.lb.session().active_profile();
        self.lb.close().await;
        let log = Log::open_postgres(&self.proxy.config, &self.copies, Some(id)).await.unwrap();
        let mut lb = Logbook::new(log.clone(), false);
        if let Some(p) = active {
            lb.set_active_profile(p).await.unwrap();
        }
        Station { log, lb, ..self }
    }

    fn online(&self) -> bool {
        self.log.store().shared().unwrap().is_online()
    }

    async fn event(&self, what: &str, f: impl Fn(&StoreEvent) -> bool) -> StoreEvent {
        let shared = self.log.store().shared().unwrap();
        let mut seen = Vec::new();
        let wait = async {
            loop {
                let e = shared.next_event().await;
                if f(&e) {
                    return e;
                }
                seen.push(e);
            }
        };
        match tokio::time::timeout(LIMIT, wait).await {
            Ok(e) => e,
            Err(_) => panic!("brak zdarzenia: {what}"),
        }
    }

    /// Zerwana sieć i zauważona utrata połączenia.
    async fn cut(&self) {
        self.proxy.set(CUT);
        self.event("offline", |e| matches!(e, StoreEvent::Offline(OfflineReason::Lost))).await;
        assert!(!self.online());
    }

    async fn back(&self) {
        self.proxy.set(PASS);
        self.log.store().shared().unwrap().reconnect().await.unwrap();
        self.event("online", |e| matches!(e, StoreEvent::Online)).await;
        assert!(self.online());
    }

    async fn calls(&self) -> Vec<String> {
        self.lb.qsos().await.unwrap().into_iter().map(|q| q.call).collect()
    }

    async fn pending(&self) -> Vec<(Uuid, PendingState)> {
        let mut out = Vec::new();
        for e in self.log.store().take_events() {
            if let StoreEvent::Pending(list) = e {
                out = list.into_iter().map(|p| (p.id, p.state)).collect();
            }
        }
        out
    }
}

/// QSO na serwerze, z pominięciem programu.
async fn on_server(c: &PgConfig) -> Vec<String> {
    let rows = sqlx::query("SELECT call FROM qso ORDER BY call").fetch_all(&mut connect(c).await).await.unwrap();
    rows.iter().map(|r| r.get(0)).collect()
}

async fn new_server_log(c: &PgConfig) -> Logbook {
    let mut lb = Logbook::new(Log::create_postgres(c, &copies()).await.unwrap(), false);
    let p = profile(&lb, "Dom", &[("station_call", "SP9XYZ"), ("my_grid", "KN09AB")]).await;
    lb.set_active_profile(p.id).await.unwrap();
    lb
}

// ---- Powiadomienia (1.1) ----

#[tokio::test]
async fn tresc_powiadomien() {
    let c = database!();
    let lb = new_server_log(&c).await;
    let options = sqlx::postgres::PgConnectOptions::new_without_pgpass()
        .host(&c.host).port(c.port).database(&c.database).username(&c.user).password(&c.password)
        .ssl_mode(if c.tls == oxilog_core::PgTls::Off { sqlx::postgres::PgSslMode::Disable } else { sqlx::postgres::PgSslMode::Require });
    let pool = sqlx::postgres::PgPoolOptions::new().max_connections(1).connect_with(options).await.unwrap();
    let mut listener = PgListener::connect_with(&pool).await.unwrap();
    listener.listen("oxilog_log").await.unwrap();
    // Powiadomienia do znacznika wysłanego po działaniu; inne testy używają tego samego kanału.
    let mut until_mark = async || {
        sql(&c, &format!("SELECT pg_notify('oxilog_log', '{{\"schema\":\"{}\",\"mark\":1}}')", c.schema)).await;
        let mut out = Vec::new();
        loop {
            let n: serde_json::Value = serde_json::from_str(listener.recv().await.unwrap().payload()).unwrap();
            if n["schema"] != c.schema.as_str() {
                continue;
            }
            if n["mark"] == 1 {
                return out;
            }
            out.push(n);
        }
    };
    let q = save(&lb, "DL1ABC").await;
    let n = until_mark().await;
    assert_eq!(n.len(), 1, "{n:?}");
    assert_eq!((&n[0]["table"], &n[0]["op"], &n[0]["ids"]), (&"qso".into(), &"insert".into(), &serde_json::json!([q.id])));
    assert!(!n[0]["client"].as_str().unwrap().is_empty());

    lb.edit_qso(q.id, QsoEdit { name: Some("Hans".into()), ..q.to_edit() }).await.unwrap();
    let n = until_mark().await;
    assert_eq!((n.len(), &n[0]["op"]), (1, &"update".into()));
    lb.delete_qso(q.id).await.unwrap();
    let n = until_mark().await;
    assert_eq!((n.len(), &n[0]["op"], &n[0]["ids"]), (1, &"delete".into(), &serde_json::json!([q.id])));

    // Import jednym powiadomieniem, a obca zmiana ponad 50 rekordów bez listy identyfikatorów.
    let adif: String = (0..60).map(|i| format!("<CALL:6>DL{i:02}AA<QSO_DATE:8>20261201<TIME_ON:4>12{i:02}<BAND:3>20m<MODE:2>CW<STATION_CALLSIGN:6>SP9XYZ<EOR>")).collect();
    lb.import_adif(&oxilog_core::adif::parse(format!("<EOH>{adif}").as_bytes()).unwrap(), ImportProfile::Auto, None).await.unwrap();
    let n = until_mark().await;
    assert_eq!((n.len(), &n[0]["reload"]), (1, &true.into()), "{n:?}");
    sql(&c, "UPDATE qso SET name = 'X'").await;
    let n = until_mark().await;
    assert_eq!((n.len(), &n[0]["reload"], n[0].get("ids"), &n[0]["client"]), (1, &true.into(), None, &"".into()));
    sql(&c, "UPDATE qso SET name = 'Y' WHERE call = 'nie ma'").await;
    assert!(until_mark().await.is_empty(), "bez zmian nie ma powiadomienia");
    lb.close().await;
}

// ---- Zmiany na żywo (1.2, 2.2) ----

/// Usługa rdzenia jednej stacji.
struct Remote(Service);

impl Remote {
    fn open(c: &PgConfig) -> Remote {
        let mut r = Remote(Service::start(|| {}).unwrap());
        let open = Request::OpenPostgres { config: Box::new(c.clone()), copies: copies(), known: None, multi_op: false };
        assert!(matches!(r.call(open), Reply::Opened { .. }));
        r
    }

    fn call(&mut self, req: Request) -> Reply {
        let id = self.0.send(req);
        loop {
            let (got, r) = self.0.recv_timeout(LIMIT).expect("brak odpowiedzi");
            if got == id {
                return r.unwrap();
            }
        }
    }

    fn event(&self, f: impl Fn(&StoreEvent) -> bool) -> (StoreEvent, Duration) {
        let start = Instant::now();
        while start.elapsed() < LIMIT {
            if let Some((0, Ok(Reply::Event(e)))) = self.0.recv_timeout(Duration::from_secs(1))
                && f(&e)
            {
                return (e, start.elapsed());
            }
        }
        panic!("brak zdarzenia");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn zmiany_drugiej_stacji() {
    let c = database!();
    let mut a = new_server_log(&c).await;
    let mut b = Remote::open(&c);
    // Zapis zaraz po otwarciu, zanim druga stacja wczyta wiersze.
    let q = save(&a, "DL1ABC").await;
    let (e, time) = b.event(|e| matches!(e, StoreEvent::Changed { .. }));
    let StoreEvent::Changed { rows, deleted, .. } = e else { unreachable!() };
    assert_eq!(rows.iter().map(|r| (r.id, r.call.as_str())).collect::<Vec<_>>(), [(q.id, "DL1ABC")]);
    assert!(deleted.is_empty() && time < Duration::from_secs(3), "{time:?}");

    // Inny program.
    sql(&c, "UPDATE qso SET name = 'Hans'").await;
    let (e, _) = b.event(|e| matches!(e, StoreEvent::Changed { .. }));
    assert!(matches!(&e, StoreEvent::Changed { rows, .. } if rows[0].name.as_deref() == Some("Hans")), "{e:?}");
    a.delete_qso(q.id).await.unwrap();
    let (e, _) = b.event(|e| matches!(e, StoreEvent::Changed { .. }));
    assert!(matches!(&e, StoreEvent::Changed { rows, deleted, .. } if rows.is_empty() && *deleted == [q.id]), "{e:?}");

    // Własnej zmiany usługa nie zgłasza.
    let sota = a.create_profile("SOTA", station(&[("station_call", "SP9XYZ/P")])).await.unwrap();
    b.event(|e| matches!(e, StoreEvent::Changed { profiles: true, .. }));
    b.call(Request::SetActiveProfile { id: sota.id });
    let Reply::Qso(own) = b.call(Request::SaveQso { qso: Box::new(qso("DL2ABC")), time: None }) else { panic!() };
    save(&a, "DL3ABC").await;
    let (e, _) = b.event(|e| matches!(e, StoreEvent::Changed { .. }));
    assert!(matches!(&e, StoreEvent::Changed { rows, .. } if rows.iter().all(|r| r.id != own.id && r.call == "DL3ABC")), "{e:?}");

    // Usunięty aktywny profil: komunikat, a po nim sesja bez profilu.
    a.delete_profile(sota.id, DeleteMode::WithQsos, Confirm::Yes { affected: 1 }).await.unwrap();
    let (e, _) = b.event(|e| matches!(e, StoreEvent::ActiveProfileDeleted(_)));
    assert!(matches!(e, StoreEvent::ActiveProfileDeleted(id) if id == sota.id));
    let Reply::Session(s) = b.call(Request::GetSession) else { panic!() };
    assert_eq!(s.active_profile(), None);
    a.close().await;
}

/// Zerwany sam nasłuch: zmiana z tego czasu jest widoczna po wczytaniu logu.
#[tokio::test]
async fn zerwany_nasluch() {
    let c = database!();
    let server = new_server_log(&c).await;
    server.close().await;
    let b = Station::open(&c).await;
    b.log.store().take_events();
    b.proxy.set(CUT_LISTENER);
    b.event("wczytanie od nowa", |e| matches!(e, StoreEvent::Reload(r) if r.contains("interrupted"))).await;
    assert!(b.online(), "sam nasłuch nie przełącza w tryb offline");
    b.lb.close().await;
}

// ---- Kopia i tryb offline (3.2–3.5) ----

#[tokio::test]
async fn praca_offline_od_utraty_do_powrotu_sieci() {
    let c = database!();
    let a = new_server_log(&c).await;
    let b = Station::open(&c).await;
    save(&a, "DL1ABC").await;
    b.event("cudze QSO", |e| matches!(e, StoreEvent::Changed { .. })).await;

    // „Utrata sieci”: bez żadnego działania użytkownika.
    let start = Instant::now();
    b.cut().await;
    assert!(start.elapsed() < Duration::from_secs(15), "{:?}", start.elapsed());
    assert_eq!(b.calls().await, ["DL1ABC"], "okna pokazują kopię");
    let mut b = b.restart().await;
    assert!(!b.online());
    b.event("otwarcie z kopii", |e| matches!(e, StoreEvent::Offline(OfflineReason::Opened { .. }))).await;
    assert_eq!(b.calls().await, ["DL1ABC"], "QSO innej stacji w kopii");
    assert!(matches!(Log::open_sqlite(&local_copy_path(&b.copies, b.lb.info().log_id)).await, Err(Error::LocalCopy)));

    // Zapis, duplikat i eksport offline.
    let start = Instant::now();
    let q = b.lb.save_qso(oxilog_core::NewQso { band: Some("20M".into()), ..qso("DL2ABC") }).await.unwrap();
    let ids = [q.id, save(&b.lb, "DL3ABC").await.id, save(&b.lb, "DL4ABC").await.id];
    assert!(start.elapsed() < Duration::from_secs(1), "{:?}", start.elapsed());
    assert_eq!(b.pending().await, ids.map(|id| (id, PendingState::Waiting)));
    assert!(b.lb.is_duplicate("DL2ABC", "20M", "CW").await.unwrap());
    let mut file = Vec::new();
    assert_eq!(b.lb.export_adif(None, &mut file, None).await.unwrap(), 4);

    // „Zamknięcie programu”: te same dane i czasy.
    let before = b.lb.qsos().await.unwrap();
    b = b.restart().await;
    assert_eq!(b.lb.qsos().await.unwrap(), before);
    assert_eq!(b.pending().await.len(), 3);

    // „Poprawiony znak” i „Usunięte przed wysłaniem”.
    let edited = b.lb.edit_qso(q.id, QsoEdit { call: "DL2ABD".into(), ..q.to_edit() }).await.unwrap();
    assert_eq!(edited.call, "DL2ABD");
    b.lb.delete_qso(ids[2]).await.unwrap();

    // „Wysłanie bufora” bez polecenia użytkownika, z QSO innej stacji z tego czasu.
    save(&a, "OK1ABC").await;
    save(&a, "OK2ABC").await;
    b.proxy.set(PASS);
    let start = Instant::now();
    b.event("wysłany bufor", |e| matches!(e, StoreEvent::Uploaded { sent: 2, rejected: 0 })).await;
    b.event("online", |e| matches!(e, StoreEvent::Online)).await;
    assert!(start.elapsed() < Duration::from_secs(20), "{:?}", start.elapsed());
    let expected = ["DL1ABC", "DL2ABD", "DL3ABC", "OK1ABC", "OK2ABC"];
    assert_eq!(on_server(&c).await, expected);
    let mut rows: Vec<String> = b.lb.qso_rows().await.unwrap().into_iter().map(|r| r.call).collect();
    rows.sort();
    assert_eq!(rows, expected);
    a.close().await;
    b.lb.close().await;
}

/// Każdy zapis, który wymaga serwera, jest offline odrzucony i niczego nie zmienia.
#[tokio::test]
async fn zablokowane_zapisy_offline() {
    let c = database!();
    let server = new_server_log(&c).await;
    let q = save(&server, "DL1ABC").await;
    server.close().await;
    let mut b = Station::open(&c).await;
    b.cut().await;
    let before = b.lb.qsos().await.unwrap();
    let profiles = b.lb.profiles().await.unwrap();
    let p = profiles[0].clone();
    let adif = oxilog_core::adif::parse(b"<EOH><CALL:6>DL7ABC<QSO_DATE:8>20261201<TIME_ON:4>1200<BAND:3>20m<MODE:2>CW<STATION_CALLSIGN:6>SP9XYZ<EOR>").unwrap();
    let cty = oxilog_core::dxcc::CtyList::parse(include_str!("../testdata/cty.csv")).unwrap();
    let source = oxilog_core::qsl::QslSource::Lotw;
    macro_rules! offline {
        ($($e:expr),* $(,)?) => { $( let r = $e.await; assert!(matches!(r, Err(Error::Offline)), "{}: {r:?}", stringify!($e)); )* };
    }
    offline![
        b.lb.create_profile("X", station(&[("station_call", "SP9XYZ")])),
        b.lb.edit_profile(p.id, "X", p.station.clone(), Confirm::Yes { affected: 1 }),
        b.lb.set_profile_locked(p.id, true),
        b.lb.delete_profile(p.id, DeleteMode::KeepQsos, Confirm::Yes { affected: 1 }),
        b.lb.delete_profile(p.id, DeleteMode::WithQsos, Confirm::Yes { affected: 1 }),
        b.lb.import_adif(&adif, ImportProfile::Auto, None),
        b.lb.recalc_dxcc(&cty),
        b.lb.import_confirmations(source, b"<EOH><CALL:6>DL1ABC<EOR>", None),
        b.lb.edit_qso(q.id, QsoEdit { name: Some("X".into()), ..q.to_edit() }),
        b.lb.delete_qso(q.id),
        b.lb.mark_cards_sent(&[q.id], "20261225"),
        b.lb.apply_card_orders(&[]),
        b.lb.import_card_requests(include_bytes!("fixtures/clublog-requests.adi")),
        b.lb.pending_uploads(UploadService::Lotw, None),
        b.lb.last_download("lotw"),
        b.lb.snapshot(),
        b.lb.receive_profiles(&[], &[]),
        b.lb.sync_import(&Default::default(), &[]),
    ];
    assert_eq!(b.lb.qsos().await.unwrap(), before);
    assert_eq!(b.lb.profiles().await.unwrap(), profiles);
    // Wybór operatora i profilu działa.
    b.lb.choose_operator(Some("SP9OP")).await.unwrap();
    b.lb.set_active_profile(p.id).await.unwrap();
    assert_eq!(save(&b.lb, "DL2ABC").await.operator.as_deref(), Some("SP9OP"));
    b.back().await;
    assert_eq!(b.lb.known_operators().await.unwrap(), ["SP9OP"]);
    // „Powrót sieci”: to samo działanie bez ponownego otwierania logu.
    assert_eq!(b.lb.edit_qso(q.id, QsoEdit { name: Some("X".into()), ..q.to_edit() }).await.unwrap().name.as_deref(), Some("X"));
    b.lb.close().await;
}

#[tokio::test]
async fn powtorzony_komunikat_wsjtx_offline() {
    let c = database!();
    new_server_log(&c).await.close().await;
    let b = Station::open(&c).await;
    b.cut().await;
    let adif = "<CALL:6>DL1ABC<QSO_DATE:8>20261225<TIME_ON:6>123400<BAND:3>20m<FREQ:6>14.074<MODE:3>FT8<EOR>";
    let saved = b.lb.save_logged_adif(adif, None, None).await.unwrap().unwrap();
    assert_eq!(saved.qso.qso_time, "2026-12-25T12:34:00Z");
    assert!(b.lb.save_logged_adif(adif, None, None).await.unwrap().is_none());
    b.back().await;
    assert_eq!(on_server(&c).await, ["DL1ABC"]);
    b.lb.close().await;
}

/// „Brak odpowiedzi serwera” i „Niepewny wynik”.
#[tokio::test]
async fn serwer_przestaje_odpowiadac() {
    let c = database!();
    new_server_log(&c).await.close().await;
    let b = Station::open(&c).await;
    b.log.store().take_events();
    b.proxy.set(HANG);
    let start = Instant::now();
    let q = save(&b.lb, "DL1ABC").await;
    assert!(start.elapsed() < Duration::from_millis(3500), "{:?}", start.elapsed());
    let start = Instant::now();
    save(&b.lb, "DL2ABC").await;
    assert!(start.elapsed() < Duration::from_millis(500), "{:?}", start.elapsed());
    b.back().await;
    assert_eq!(on_server(&c).await, ["DL1ABC", "DL2ABC"]);

    // Serwer zapisał QSO, a odpowiedź zginęła.
    b.log.store().take_events();
    b.proxy.set(LOSE_REPLY_AND_CUT);
    let q3 = save(&b.lb, "DL3ABC").await;
    assert_eq!(b.pending().await, [(q3.id, PendingState::Uncertain)]);
    assert!(matches!(b.lb.edit_qso(q3.id, QsoEdit { call: "DL9ABC".into(), ..q3.to_edit() }).await, Err(Error::QsoUncertain)));
    assert!(matches!(b.lb.delete_qso(q3.id).await, Err(Error::QsoUncertain)));
    assert_eq!(on_server(&c).await.len(), 3, "zapis dotarł");
    b.back().await;
    assert_eq!(on_server(&c).await, ["DL1ABC", "DL2ABC", "DL3ABC"], "bez drugiego egzemplarza");
    assert!(b.lb.delete_qso(q.id).await.is_ok());
    b.lb.close().await;
}

/// „Utrata sieci”, gdy serwer milknie bez zerwania połączenia, a użytkownik nic nie robi.
#[tokio::test]
async fn cisza_w_sieci_bez_dzialania_uzytkownika() {
    let c = database!();
    new_server_log(&c).await.close().await;
    let b = Station::open(&c).await;
    b.proxy.set(HANG);
    let start = Instant::now();
    b.event("offline", |e| matches!(e, StoreEvent::Offline(OfflineReason::Lost))).await;
    assert!(start.elapsed() < Duration::from_secs(15), "{:?}", start.elapsed());
    b.lb.close().await;
}

/// „Odrzucone dane”: błąd, a bufor jest pusty.
#[tokio::test]
async fn brak_prawa_zapisu() {
    let c = database!();
    new_server_log(&c).await.close().await;
    let b = Station::open(&c).await;
    b.log.store().take_events();
    sql(&c, "REVOKE INSERT ON qso FROM CURRENT_USER").await;
    assert!(matches!(b.lb.save_qso(qso("DL1ABC")).await, Err(Error::NoPermission(_))));
    assert!(b.online() && b.pending().await.is_empty() && b.calls().await.is_empty());
    b.lb.close().await;
}

// ---- Powrót połączenia (4.1–4.4) ----

#[tokio::test]
async fn przerwana_wysylka() {
    let c = database!();
    new_server_log(&c).await.close().await;
    let b = Station::open(&c).await;
    b.cut().await;
    for i in 0..10 {
        save(&b.lb, &format!("DL{i}ABC")).await;
    }
    b.log.store().take_events();
    // Pięć zatwierdzonych, ale odpowiedź na piąte ginie razem z połączeniem.
    b.proxy.set(CUT_AFTER_COMMITS + 4);
    b.log.store().shared().unwrap().reconnect().await.unwrap();
    b.event("przerwana wysyłka", |e| matches!(e, StoreEvent::Uploaded { sent: 4, .. })).await;
    assert_eq!(on_server(&c).await.len(), 5);
    assert!(!b.online());
    // QSO zapisane w trakcie wysyłki idzie razem z resztą.
    b.proxy.set(PASS);
    b.log.store().shared().unwrap().reconnect().await.unwrap();
    let during = async {
        tokio::time::sleep(Duration::from_millis(60)).await;
        save(&b.lb, "OK1ABC").await;
    };
    tokio::join!(during, b.event("online", |e| matches!(e, StoreEvent::Online)));
    let mut expected: Vec<String> = (0..10).map(|i| format!("DL{i}ABC")).collect();
    expected.push("OK1ABC".into());
    assert_eq!(on_server(&c).await, expected);
    b.lb.close().await;
}

#[tokio::test]
async fn inny_log_pod_tym_samym_adresem() {
    let c = database!();
    new_server_log(&c).await.close().await;
    let b = Station::open(&c).await;
    b.cut().await;
    save(&b.lb, "DL1ABC").await;
    sql(&c, "UPDATE log_meta SET log_id = gen_random_uuid()").await;
    b.proxy.set(PASS);
    b.log.store().shared().unwrap().reconnect().await.unwrap();
    b.event("inny log", |e| matches!(e, StoreEvent::ReconnectFailed(e) if matches!(**e, Error::OtherLog))).await;
    assert!(!b.online() && on_server(&c).await.is_empty());
    assert_eq!(b.calls().await, ["DL1ABC"]);
    b.lb.close().await;
}

/// „Jedno odrzucone”, ponowna wysyłka po poprawieniu i przy następnym otwarciu.
#[tokio::test]
async fn odrzucone_qso() {
    let c = database!();
    let server = new_server_log(&c).await;
    server.close().await;
    let b = Station::open(&c).await;
    b.cut().await;
    let bad = save(&b.lb, "DL1ABC").await;
    save(&b.lb, "DL2ABC").await;
    save(&b.lb, "DL3ABC").await;
    sql(&c, "ALTER TABLE qso ADD CONSTRAINT test CHECK (call NOT IN ('DL1ABC', 'DL1ABX'))").await;
    b.proxy.set(PASS);
    b.log.store().shared().unwrap().reconnect().await.unwrap();
    let e = b.event("odrzucone", |e| matches!(e, StoreEvent::Rejected { .. })).await;
    assert!(matches!(&e, StoreEvent::Rejected { call, reason, .. } if call == "DL1ABC" && reason.contains("test")), "{e:?}");
    let e = b.event("bufor", |e| matches!(e, StoreEvent::Pending(_))).await;
    let StoreEvent::Pending(list) = e else { unreachable!() };
    assert_eq!((list.len(), list[0].id, list[0].state), (1, bad.id, PendingState::Rejected));
    assert!(list[0].reason.as_ref().unwrap().contains("test"));
    b.event("dwa wysłane", |e| matches!(e, StoreEvent::Uploaded { sent: 2, rejected: 1 })).await;
    b.event("online", |e| matches!(e, StoreEvent::Online)).await;
    assert_eq!(on_server(&c).await, ["DL2ABC", "DL3ABC"]);
    assert_eq!(b.lb.qso_rows().await.unwrap().len(), 3, "odrzucone zostaje w oknie Log");

    // Poprawione, ale nadal złe, a potem przy ponownym otwarciu już przyjęte.
    let q = b.lb.qso(bad.id).await.unwrap();
    b.lb.edit_qso(bad.id, QsoEdit { call: "DL1ABX".into(), ..q.to_edit() }).await.unwrap();
    b.event("znów odrzucone", |e| matches!(e, StoreEvent::Rejected { call, .. } if call == "DL1ABX")).await;
    sql(&c, "ALTER TABLE qso DROP CONSTRAINT test").await;
    let b = b.restart().await;
    b.event("wysłane", |e| matches!(e, StoreEvent::Uploaded { sent: 1, rejected: 0 })).await;
    b.event("wczytanie", |e| matches!(e, StoreEvent::Reload(_))).await;
    assert_eq!(on_server(&c).await, ["DL1ABX", "DL2ABC", "DL3ABC"]);
    b.lb.close().await;
}

/// „Profil usunięty na serwerze”, „Profil zmieniony na serwerze”, „Ten sam numer na dwóch stacjach”.
#[tokio::test]
async fn profile_i_numery_przy_wysylce() {
    let c = database!();
    let mut a = new_server_log(&c).await;
    let sota = profile(&a, "SOTA", &[("station_call", "SP9XYZ/P")]).await;
    let mut b = Station::open(&c).await;
    b.cut().await;
    let number = |call: &str| oxilog_core::NewQso { stx: Some(15), ..qso(call) };
    let home = b.lb.save_qso(number("DL1ABC")).await.unwrap();
    b.activate("SOTA").await;
    let summit = save(&b.lb, "DL2ABC").await;

    a.save_qso(number("OK1ABC")).await.unwrap();
    a.delete_profile(sota.id, DeleteMode::KeepQsos, Confirm::No).await.unwrap();
    let p = a.profiles().await.unwrap().remove(0);
    a.edit_profile(p.id, "Dom", station(&[("station_call", "SP9XYZ"), ("my_grid", "JO90AB")]), Confirm::Yes { affected: 1 }).await.unwrap();

    b.proxy.set(PASS);
    b.log.store().shared().unwrap().reconnect().await.unwrap();
    b.event("odtworzony profil", |e| matches!(e, StoreEvent::ProfileRestored(name) if name == "SOTA")).await;
    b.event("online", |e| matches!(e, StoreEvent::Online)).await;
    assert_eq!(a.qso(home.id).await.unwrap().station.text("my_grid"), Some("JO90AB"));
    let q = a.qso(summit.id).await.unwrap();
    assert_eq!((q.profile_id, q.station.text("station_call")), (Some(sota.id), Some("SP9XYZ/P")));
    assert_eq!(a.qsos().await.unwrap().iter().filter(|q| q.stx == Some(15)).count(), 2);
    a.close().await;
    b.lb.close().await;
}

#[tokio::test]
async fn stan_wyslania_po_utracie_polaczenia() {
    let c = database!();
    let a = new_server_log(&c).await;
    let mut ids = Vec::new();
    for i in 0..20 {
        ids.push(save(&a, &format!("DL{i}ABC")).await.id);
    }
    let b = Station::open(&c).await;
    b.proxy.set(CUT);
    assert_eq!(b.lb.mark_uploaded(UploadService::Lotw, &ids[..10], "20261225").await.unwrap(), 10);
    b.back().await;
    // Stan zapamiętany tuż przed zamknięciem programu trafia na serwer po ponownym otwarciu.
    b.proxy.set(CUT);
    assert_eq!(b.lb.mark_uploaded(UploadService::Lotw, &ids[10..], "20261225").await.unwrap(), 10);
    b.proxy.set(PASS);
    let b = b.restart().await;
    b.event("online", |e| matches!(e, StoreEvent::Online)).await;
    let sent = SentState { code: Some('Y'), date: Some("20261225".into()) };
    assert!(a.qsos().await.unwrap().iter().all(|q| q.upload.lotw == sent));
    assert!(b.lb.pending_uploads(UploadService::Lotw, None).await.unwrap().qsos.is_empty());
    a.close().await;
    b.lb.close().await;
}

/// „Nowy komputer” i złe hasło, które nie otwiera kopii.
#[tokio::test]
async fn otwarcie_bez_sieci() {
    let c = database!();
    let server = new_server_log(&c).await;
    let id = server.info().log_id;
    server.close().await;
    let b = Station::open(&c).await;
    b.proxy.set(CUT);
    for known in [None, Some(id)] {
        let r = Log::open_postgres(&b.proxy.config, &copies(), known).await;
        assert!(matches!(r, Err(Error::ConnectionLost(_))), "{r:?}");
    }
    let bad = PgConfig { password: "nie-to-haslo".into(), ..b.config.clone() };
    let r = Log::open_postgres(&bad, &b.copies, Some(id)).await;
    assert!(matches!(r, Err(Error::LoginRejected(_))), "{r:?}");
    b.lb.close().await;
}
