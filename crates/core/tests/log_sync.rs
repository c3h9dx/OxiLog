//! Uzgadnianie dwóch logów na bazie (add-log-sync-import).

mod common;
use std::sync::Arc;
use std::time::Duration;

use common::*;
use oxilog_core::model::{CardSent, CardState, CardVia, Confirmation, Confirmations, QsoRecord, SentState, UploadStatus, new_id};
use oxilog_core::sync::{LogSnapshot, ProfileQuestion, ProfilesOutcome, QuestionKind, SyncOutcome, SyncReport};
use oxilog_core::{Confirm, DeleteMode, Error, Log, Logbook, QsoProfile, Reply, Request, Service};

const SOTA: &[(&str, &str)] = &[("station_call", "SP9XYZ/P"), ("my_grid", "KN09AB"), ("my_sota_ref", "SP/BZ-001")];

/// QSO o podanym czasie 2026-12-20, zapisane w logu z podanym profilem.
async fn add(lb: &Logbook, call: &str, time: &str, profile: Option<&QsoProfile>) -> QsoRecord {
    let r = QsoRecord {
        id: new_id(),
        profile_id: profile.map(|p| p.id),
        qso_time: format!("2026-12-20T{time}Z"),
        operator: None,
        qso: qso(call),
        qsl: Default::default(),
        upload: Default::default(),
        card_sent: Default::default(),
        adif_extra: None,
    };
    lb.import_qsos(vec![r.clone()], None).await.unwrap();
    r
}

async fn import(master: &Logbook, slave: &Logbook) -> SyncReport {
    match master.sync_import(&slave.snapshot().await.unwrap(), &[]).await.unwrap() {
        SyncOutcome::Done(r) => r,
        q => panic!("{q:?}"),
    }
}

async fn ask(master: &Logbook, slave: &LogSnapshot, approved: &[ProfileQuestion]) -> Vec<ProfileQuestion> {
    match master.sync_import(slave, approved).await.unwrap() {
        SyncOutcome::NeedsApproval(q) => q,
        r => panic!("{r:?}"),
    }
}

async fn send(slave: &Logbook, profiles: &[QsoProfile]) -> (u64, u64) {
    match slave.receive_profiles(profiles, &[]).await.unwrap() {
        ProfilesOutcome::Done { created, already_present } => (created, already_present),
        q => panic!("{q:?}"),
    }
}

/// Zmienia lokator profilu, zdejmując najpierw blokadę.
async fn move_to(lb: &Logbook, p: &QsoProfile, grid: &str) {
    lb.set_profile_locked(p.id, false).await.unwrap();
    let mut station = p.station.clone();
    station.set("my_grid", grid).unwrap();
    let affected = lb.profile_qso_count(p.id).await.unwrap();
    lb.edit_profile(p.id, &p.name, station, Confirm::Yes { affected }).await.unwrap();
}

/// Zadanie 1.1: migawka zapisana do pustego logu wraca bez zmian.
#[tokio::test]
async fn migawka_zachowuje_wszystkie_dane() {
    let slave = logbook().await;
    let p = profile(&slave, "SOTA", SOTA).await;
    add(&slave, "OK1ABC", "10:00:00", None).await;
    let mut full = QsoRecord {
        id: new_id(),
        profile_id: Some(p.id),
        qso_time: "2026-12-20T11:00:00Z".into(),
        operator: Some("SP9ABC".into()),
        qso: qso("DL1ABC"),
        qsl: Confirmations { lotw: Confirmation { rcvd: oxilog_core::model::QslRcvd::Yes, date: Some("20261221".into()) }, ..Default::default() },
        upload: UploadStatus { clublog: SentState { code: Some('M'), date: Some("20261220".into()) }, ..Default::default() },
        card_sent: Default::default(),
        adif_extra: Some("<NOTES:4>abcd".into()),
    };
    full.qso.overrides.set("my_grid", "JO90").unwrap();
    full.qso.tx_pwr = Some(5.0);
    full.qso.dxcc.dxcc = Some(230);
    full.qso.solar.k_index = Some(3);
    full.qso.prop.prop_mode = Some("ES".into());
    full.qso.refs.iota = Some("EU-132".into());
    full.qso.comment = Some("tnx".into());
    slave.import_qsos(vec![full.clone()], None).await.unwrap();

    let snapshot = slave.snapshot().await.unwrap();
    assert_eq!(snapshot.profiles, [p]);
    assert_eq!(snapshot.qsos.len(), 2);
    assert_eq!(snapshot.qsos[1], full, "surowe nadpisania i pola dodatkowe");

    let master = logbook().await;
    assert_eq!(import(&master, &slave).await.new, 2);
    assert_eq!(master.snapshot().await.unwrap(), snapshot);

    let again = import(&master, &slave).await;
    assert_eq!((again.new, again.already_imported, again.mismatched.len()), (0, 2, 0));
    assert_eq!(master.snapshot().await.unwrap(), snapshot, "drugi import niczego nie zmienia");
}

/// Zadanie 2.1: trzy importy z jedną kopią.
#[tokio::test]
async fn kopia_profilu_i_kolejne_importy() {
    let (master, slave) = (logbook().await, logbook().await);
    let p = profile(&master, "SOTA SP/BZ-001", SOTA).await;
    let other = profile(&slave, "Inny", &[("station_call", "SP9XYZ")]).await;
    assert_eq!(send(&slave, std::slice::from_ref(&p)).await, (1, 0));
    move_to(&slave, &p, "KN09AC").await;
    for i in 0..10 {
        add(&slave, "DL1ABC", &format!("{:02}:00:00", i + 1), Some(&p)).await;
    }
    add(&slave, "OK1ABC", "12:00:00", Some(&other)).await;

    // Anulowanie: bez drugiego wywołania nie ma niczego, także z profilu bez pytania.
    let before = master.snapshot().await.unwrap();
    let data = slave.snapshot().await.unwrap();
    let questions = ask(&master, &data, &[]).await;
    assert_eq!(questions.len(), 1);
    assert_eq!((questions[0].kind, questions[0].differences().len()), (QuestionKind::Copy, 1));
    assert_eq!(master.snapshot().await.unwrap(), before);

    let SyncOutcome::Done(r) = master.sync_import(&data, &questions).await.unwrap() else { panic!() };
    assert_eq!((r.new, r.profiles_created), (11, 2));
    let same_name: Vec<_> = master.profiles().await.unwrap().into_iter().filter(|m| m.name == p.name).collect();
    assert_eq!(same_name.len(), 2);
    let copy = same_name.iter().find(|m| m.id != p.id).unwrap();
    assert_eq!(copy.station.text("my_grid"), Some("KN09AC"));
    assert_eq!(master.profile(p.id).await.unwrap(), p, "profil mastera bez zmian");
    assert_eq!(master.profile_qso_count(copy.id).await.unwrap(), 10);

    for i in 0..5 {
        add(&slave, "DL2ABC", &format!("{:02}:30:00", i + 1), Some(&p)).await;
    }
    let r = import(&master, &slave).await;
    assert_eq!((r.new, r.already_imported, r.mismatched.len(), r.profiles_created), (5, 11, 0, 0));
    assert_eq!(master.profile_qso_count(copy.id).await.unwrap(), 15);
    assert_eq!(import(&master, &slave).await.already_imported, 16);
}

#[tokio::test]
async fn profil_zmieniony_miedzy_pytaniem_a_zapisem() {
    let (master, slave) = (logbook().await, logbook().await);
    let a = profile(&master, "A", SOTA).await;
    let b = profile(&master, "B", SOTA).await;
    send(&slave, &[a.clone(), b.clone()]).await;
    move_to(&slave, &a, "KN09AC").await;
    add(&slave, "DL1ABC", "10:00:00", Some(&a)).await;
    add(&slave, "DL2ABC", "10:00:00", Some(&b)).await;
    let data = slave.snapshot().await.unwrap();
    let first = ask(&master, &data, &[]).await;
    assert_eq!(first.len(), 1);

    move_to(&master, &b, "JO90").await;
    let second = ask(&master, &data, &first).await;
    assert_eq!(second.iter().map(|q| q.slave.name.as_str()).collect::<Vec<_>>(), ["A", "B"]);
    assert!(master.qsos().await.unwrap().is_empty());
    assert!(matches!(master.sync_import(&data, &second).await.unwrap(), SyncOutcome::Done(r) if r.new == 2));
}

#[tokio::test]
async fn blad_zapisu_i_niespojne_dane_nie_zmieniaja_mastera() {
    let log = Log::create_in_memory().await.unwrap();
    let store = log.store().clone();
    let master = Logbook::new(log, false);
    add(&master, "SP1ABC", "09:00:00", None).await;
    let slave = logbook().await;
    let p = profile(&slave, "SOTA", SOTA).await;
    add(&slave, "DL1ABC", "10:00:00", Some(&p)).await;
    add(&slave, "DL2ABC", "11:00:00", Some(&p)).await;
    let before = master.snapshot().await.unwrap();

    sqlx::query("CREATE TRIGGER fail BEFORE INSERT ON qso WHEN NEW.call = 'DL2ABC' BEGIN SELECT RAISE(ABORT, 'test'); END")
        .execute(store.pool())
        .await
        .unwrap();
    let mut data = slave.snapshot().await.unwrap();
    assert!(matches!(master.sync_import(&data, &[]).await, Err(Error::Db(_))));
    assert_eq!(master.snapshot().await.unwrap(), before);

    data.profiles.clear();
    assert!(matches!(master.sync_import(&data, &[]).await, Err(Error::SyncInvalidData(_))));
    assert_eq!(master.snapshot().await.unwrap(), before);
}

#[tokio::test]
async fn zmiany_po_imporcie() {
    let (master, slave) = (logbook().await, logbook().await);
    let edited = add(&slave, "DL1ABC", "10:00:00", None).await;
    let deleted = add(&slave, "DL2ABC", "11:00:00", None).await;
    assert_eq!(import(&master, &slave).await.new, 2);

    // Raport poprawiony na slave: niezgodne, master bez zmian. Usunięte QSO wraca.
    let mut edit = slave.qso(edited.id).await.unwrap().to_edit();
    edit.rst_rcvd = Some("57".into());
    slave.edit_qso(edited.id, edit).await.unwrap();
    master.delete_qso(deleted.id).await.unwrap();
    let r = import(&master, &slave).await;
    assert_eq!((r.new, r.already_imported), (1, 0));
    assert_eq!(r.mismatched.len(), 1);
    assert_eq!((r.mismatched[0].id, r.mismatched[0].differences[0].field.as_str()), (edited.id, "RST_RCVD"));
    assert_eq!(master.qso(edited.id).await.unwrap().rst_rcvd.as_deref(), Some("579"));
    assert!(master.qso(deleted.id).await.is_ok());

    // Ta sama łączność z innym identyfikatorem (np. przez ADIF) nie wchodzi drugi raz.
    let there = add(&master, "OK1ABC", "12:00:00", None).await;
    let here = add(&slave, "OK1ABC", "12:02:00", None).await;
    let r = import(&master, &slave).await;
    assert_eq!((r.new, r.double_logged.len()), (0, 1));
    assert_eq!((r.double_logged[0].slave_id, r.double_logged[0].master_id), (here.id, there.id));
}

/// Zadanie 2.2: wysyłka, blokada, niezgodność i ostrzeżenie o takim samym profilu.
#[tokio::test]
async fn wysylka_profili_na_slave() {
    let (master, slave) = (logbook().await, logbook().await);
    let p = profile(&master, "SOTA SP/BZ-001", SOTA).await;
    let q = profile(&master, "Dom", &[("station_call", "SP9XYZ")]).await;
    assert_eq!(send(&slave, std::slice::from_ref(&p)).await, (1, 0));
    assert_eq!(slave.profile(p.id).await.unwrap(), QsoProfile { locked: true, ..p.clone() });
    assert!(!master.profile(p.id).await.unwrap().locked);

    slave.set_profile_locked(p.id, false).await.unwrap();
    assert_eq!(send(&slave, std::slice::from_ref(&p)).await, (0, 1));
    assert!(!slave.profile(p.id).await.unwrap().locked, "zdjęta blokada zostaje");

    // Jeden niezgodny profil odrzuca wszystkie; sama nazwa też jest różnicą.
    move_to(&slave, &p, "KN09AC").await;
    let before = slave.snapshot().await.unwrap();
    let Err(Error::SyncProfilesDiffer(d)) = slave.receive_profiles(&[q.clone(), p.clone()], &[]).await else { panic!() };
    assert_eq!((d.len(), d[0].name.as_str()), (1, "SOTA SP/BZ-001"));
    assert_eq!((d[0].differences[0].master.as_deref(), d[0].differences[0].slave.as_deref()), (Some("KN09AB"), Some("KN09AC")));
    slave.edit_profile(p.id, "Nowa nazwa", p.station.clone(), Confirm::No).await.unwrap();
    let Err(Error::SyncProfilesDiffer(d)) = slave.receive_profiles(std::slice::from_ref(&p), &[]).await else { panic!() };
    assert_eq!((d[0].differences.len(), d[0].differences[0].slave.as_deref()), (1, Some("Nowa nazwa")));
    assert_eq!(slave.snapshot().await.unwrap().profiles.len(), before.profiles.len());

    // Taki sam profil założony ręcznie: pytanie, a po zgodzie oba.
    let own = profile(&slave, "Dom", &[("station_call", "SP9XYZ")]).await;
    let ProfilesOutcome::NeedsApproval(ask) = slave.receive_profiles(std::slice::from_ref(&q), &[]).await.unwrap() else { panic!() };
    assert_eq!((ask.len(), ask[0].kind, ask[0].slave.id), (1, QuestionKind::Duplicate, own.id));
    assert!(slave.profile(q.id).await.is_err(), "bez zgody nic nie zapisano");
    let done = slave.receive_profiles(std::slice::from_ref(&q), &ask).await.unwrap();
    assert_eq!(done, ProfilesOutcome::Done { created: 1, already_present: 0 });
    assert!(slave.profile(own.id).await.is_ok() && slave.profile(q.id).await.is_ok());
}

/// Zadanie 2.3: cała droga na dwóch logach.
#[tokio::test]
async fn cala_droga() {
    let (master, mut slave) = (logbook().await, logbook().await);
    let p = profile(&master, "SOTA SP/BZ-001", SOTA).await;
    assert_eq!(send(&slave, std::slice::from_ref(&p)).await, (1, 0));

    // Logowanie na zablokowanym profilu działa.
    slave.set_active_profile(p.id).await.unwrap();
    let first = save(&slave, "DL1ABC").await;
    let r = import(&master, &slave).await;
    assert_eq!((r.new, r.profiles_created), (1, 0));
    assert_eq!(master.qso(first.id).await.unwrap(), first);

    assert!(matches!(slave.edit_profile(p.id, "X", p.station.clone(), Confirm::No).await, Err(Error::ProfileLocked)));
    move_to(&slave, &p, "KN09AC").await;
    let second = save(&slave, "DL2ABC").await;
    let data = slave.snapshot().await.unwrap();
    let questions = ask(&master, &data, &[]).await;
    let SyncOutcome::Done(r) = master.sync_import(&data, &questions).await.unwrap() else { panic!() };
    assert_eq!((r.new, r.already_imported, r.mismatched.len(), r.profiles_created), (1, 0, 1, 1));
    assert_eq!(r.mismatched[0].id, first.id);
    assert_eq!(master.qso(first.id).await.unwrap().station.text("my_grid"), Some("KN09AB"));
    let imported = master.qso(second.id).await.unwrap();
    assert_eq!(imported.station.text("my_grid"), Some("KN09AC"));
    assert_ne!(imported.profile_id, Some(p.id));
    assert_eq!(master.qsos().await.unwrap().len(), 2);
}

/// QSO po usunięciu profilu z zachowaniem QSO zostaje bez profilu, z własnymi danymi.
#[tokio::test]
async fn qso_bez_profilu() {
    let (master, mut slave) = (logbook().await, logbook().await);
    let p = profile(&slave, "SOTA", SOTA).await;
    let r = add(&slave, "DL1ABC", "10:00:00", Some(&p)).await;
    slave.delete_profile(p.id, DeleteMode::KeepQsos, Confirm::Yes { affected: 1 }).await.unwrap();
    assert_eq!(import(&master, &slave).await.new, 1);
    let q = master.qso(r.id).await.unwrap();
    assert_eq!((q.profile_id, q.station.text("my_grid")), (None, Some("KN09AB")));
}

/// Zadanie 3.1: polecenia usługi z pytaniem, zgodą i zmianą logu.
#[test]
fn polecenia_uslugi() {
    let (master_file, slave_file) = (TempLog::new(), TempLog::new());
    let mut svc = Service::start(|| {}).unwrap();
    let mut call = |req| {
        svc.send(req);
        svc.recv_timeout(Duration::from_secs(10)).expect("brak wyniku").1
    };
    let Ok(Reply::Opened { info: slave, .. }) = call(Request::CreateLog { path: slave_file.0.clone(), multi_op: false }) else { panic!() };
    let Ok(Reply::Profile(own)) = call(Request::CreateProfile { name: "Dom".into(), station: station(SOTA) }) else { panic!() };
    call(Request::SetActiveProfile { id: own.id }).unwrap();
    call(Request::SaveQso(Box::new(qso("DL1ABC")))).unwrap();
    let sent = QsoProfile { id: new_id(), ..own };
    let receive = |approved| Request::ReceiveProfiles { log_id: slave.log_id, profiles: vec![sent.clone()], approved };
    let Ok(Reply::ProfilesReceived(ProfilesOutcome::NeedsApproval(q))) = call(receive(vec![])) else { panic!() };
    let done = call(receive(q));
    assert!(matches!(done, Ok(Reply::ProfilesReceived(ProfilesOutcome::Done { created: 1, already_present: 0 }))), "{done:?}");
    let Ok(Reply::SyncSnapshot { log_id, snapshot }) = call(Request::SyncSnapshot) else { panic!() };
    assert_eq!((log_id, snapshot.qsos.len(), snapshot.profiles.len()), (slave.log_id, 1, 2));

    let Ok(Reply::Opened { info: master, .. }) = call(Request::CreateLog { path: master_file.0.clone(), multi_op: false }) else { panic!() };
    call(Request::CreateProfile { name: "Dom".into(), station: station(SOTA) }).unwrap();
    assert!(matches!(call(receive(vec![])), Err(Error::LogChanged)));
    let import = |log_id, approved| Request::SyncImport { log_id, slave: Arc::clone(&snapshot), approved };
    assert!(matches!(call(import(slave.log_id, vec![])), Err(Error::LogChanged)));
    let Ok(Reply::SyncImported(SyncOutcome::NeedsApproval(q))) = call(import(master.log_id, vec![])) else { panic!() };
    let done = call(import(master.log_id, q));
    assert!(matches!(&done, Ok(Reply::SyncImported(SyncOutcome::Done(r))) if r.new == 1 && r.profiles_created == 1), "{done:?}");
}

/// add-import-problems-window 1.3, „Rekord jak w eksporcie”, „Różnica z profilu” i „Podwójnie
/// zalogowane QSO”: rekordy w raporcie są takie same jak w eksporcie ADIF slave.
#[tokio::test]
async fn rekordy_raportu_jak_w_eksporcie_slave() {
    use oxilog_core::adif;
    let (master, slave) = (logbook().await, logbook().await);
    let p = profile(&slave, "SOTA", SOTA).await;
    let mut full = QsoRecord {
        id: new_id(),
        profile_id: Some(p.id),
        qso_time: "2026-12-20T11:00:00Z".into(),
        operator: Some("SP9ABC".into()),
        qso: qso("OK1ABC"),
        qsl: Confirmations { lotw: Confirmation { rcvd: oxilog_core::model::QslRcvd::Yes, date: Some("20261221".into()) }, ..Default::default() },
        upload: UploadStatus { clublog: SentState { code: Some('M'), date: Some("20261220".into()) }, ..Default::default() },
        card_sent: Default::default(),
        adif_extra: Some("<NOTES:4>abcd".into()),
    };
    full.qso.overrides.set("my_cq_zone", 15i64).unwrap();
    full.qso.tx_pwr = Some(5.0);
    full.qso.dxcc.dxcc = Some(503);
    full.qso.solar.k_index = Some(3);
    full.qso.prop.prop_mode = Some("ES".into());
    full.qso.refs.sota_ref = Some("OK/MO-001".into());
    full.qso.comment = Some("tnx".into());
    slave.import_qsos(vec![full.clone()], None).await.unwrap();
    import(&master, &slave).await;

    move_to(&slave, &p, "KN09AC").await;
    add(&master, "DL1ABC", "12:30:00", None).await;
    let double = add(&slave, "DL1ABC", "12:32:00", Some(&p)).await;
    let r = import(&master, &slave).await;
    let ([m], [d]) = (r.mismatched.as_slice(), r.double_logged.as_slice()) else { panic!("{r:?}") };
    assert!(m.differences.iter().any(|d| d.field == "MY_GRIDSQUARE"), "{:?}", m.differences);
    for (id, record) in [(full.id, &m.record), (double.id, &d.record)] {
        let mut out = Vec::new();
        slave.export_adif(Some(&[id]), &mut out, None).await.unwrap();
        assert_eq!(adif::parse(&out).unwrap().records, std::slice::from_ref(record));
    }
    let get = |name| adif::get(&m.record, name);
    assert_eq!(get("APP_OXILOG_PROFILE_NAME"), Some("SOTA"));
    assert_eq!((get("MY_SOTA_REF"), get("NOTES"), get("MY_GRIDSQUARE")), (Some("SP/BZ-001"), Some("abcd"), Some("KN09AC")));
    assert_eq!((adif::get(&d.record, "TIME_ON"), d.master_time.as_str()), (Some("123200"), "2026-12-20T12:30:00Z"));
}

/// add-qsl-card-sending 3.1: „Karta w kolejce na slave”, „Karta obsłużona na masterze”
/// i niepoprawne dane karty.
#[tokio::test]
async fn wlasna_karta_w_synchronizacji() {
    let (master, slave) = (logbook().await, logbook().await);
    let queued = CardSent { state: CardState::Queued, date: None, via: Some(CardVia::Bureau), manager: Some("SP9ZZ".into()) };
    let r = QsoRecord {
        id: new_id(),
        profile_id: None,
        qso_time: "2026-12-20T10:00:00Z".into(),
        operator: None,
        qso: qso("DL1ABC"),
        qsl: Default::default(),
        upload: Default::default(),
        card_sent: queued.clone(),
        adif_extra: None,
    };
    slave.import_qsos(vec![r.clone()], None).await.unwrap();
    let plain = add(&slave, "OK1ABC", "11:00:00", None).await;
    assert_eq!(import(&master, &slave).await.new, 2);
    assert_eq!(master.qso(r.id).await.unwrap().card_sent, queued);

    let q = master.qso(plain.id).await.unwrap();
    let mut e = q.to_edit();
    e.card_sent.state = Some((CardState::Sent, Some("20261222".into())));
    e.card_sent.via = Some(Some(CardVia::Bureau));
    e.card_sent.manager = Some(Some("SP9ZZ".into()));
    let handled = master.edit_qso(q.id, e).await.unwrap().card_sent;
    let again = import(&master, &slave).await;
    assert_eq!((again.new, again.already_imported, again.mismatched.len()), (0, 2, 0));
    assert_eq!(master.qso(plain.id).await.unwrap().card_sent, handled);

    for (what, card) in [
        ("zła data", CardSent { state: CardState::Sent, date: Some("2026-12-22".into()), ..Default::default() }),
        ("data bez wysłania", CardSent { date: Some("20261222".into()), ..queued.clone() }),
        ("pusty manager", CardSent { manager: Some(String::new()), ..Default::default() }),
        ("manager ze spacją", CardSent { manager: Some("SP9ZZ ".into()), ..Default::default() }),
    ] {
        let mut data = slave.snapshot().await.unwrap();
        data.qsos[0].card_sent = card;
        assert!(matches!(master.sync_import(&data, &[]).await, Err(Error::SyncInvalidData(_))), "{what}");
    }
}
