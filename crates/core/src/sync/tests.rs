//! Reguły uzgadniania na danych w pamięci (add-log-sync-import, zadania 1.2, 1.3 i 3.2).

use super::*;
use crate::model::{CardSent, CardVia, Confirmation, DxccFields, SentState};

fn profile(name: &str, grid: &str) -> QsoProfile {
    let station = StationValues::new().with("station_call", "SP9XYZ/P").unwrap().with("my_grid", grid).unwrap();
    QsoProfile { id: new_id(), name: name.into(), locked: false, station }
}

fn record(call: &str, time: &str, profile: Option<&QsoProfile>) -> QsoRecord {
    QsoRecord {
        id: new_id(),
        profile_id: profile.map(|p| p.id),
        qso_time: format!("2026-12-20T{time}Z"),
        operator: Some("SP9ABC".into()),
        qso: NewQso {
            call: call.into(),
            freq_hz: Some(14_025_000),
            band: Some("20M".into()),
            mode: "CW".into(),
            rst_sent: Some("599".into()),
            rst_rcvd: Some("59".into()),
            ..Default::default()
        },
        qsl: Default::default(),
        upload: Default::default(),
        card_sent: Default::default(),
        adif_extra: None,
    }
}

fn log(profiles: &[&QsoProfile], qsos: &[&QsoRecord]) -> LogSnapshot {
    LogSnapshot { profiles: profiles.iter().map(|p| (*p).clone()).collect(), qsos: qsos.iter().map(|r| (*r).clone()).collect() }
}

/// Różnice jednego QSO obecnego w obu logach.
fn compare(master: &LogSnapshot, slave: &LogSnapshot) -> Vec<FieldDiff> {
    let plan = plan(master, slave).unwrap();
    assert!(plan.qsos.is_empty() && plan.profiles.is_empty() && plan.questions.is_empty());
    match plan.report.mismatched.as_slice() {
        [] => {
            assert_eq!(plan.report.already_imported, 1);
            Vec::new()
        }
        [m] => m.differences.clone(),
        more => panic!("{more:?}"),
    }
}

fn fields(d: &[FieldDiff]) -> Vec<&str> {
    d.iter().map(|d| d.field.as_str()).collect()
}

fn set(p: &QsoProfile, column: &str, value: &str) -> QsoProfile {
    let mut p = p.clone();
    p.station.set(column, value).unwrap();
    p
}

#[test]
fn porownanie_profili() {
    let a = profile("SP DX 2025", "KN09AB");
    let next = QsoProfile { name: "SP DX 2026".into(), ..a.clone() };
    assert!(!same_profile(&a, &next), "inny rok w nazwie");
    assert!(same_profile(&a, &QsoProfile { locked: true, ..a.clone() }), "blokada się nie liczy");
    assert!(!same_profile(&a, &set(&a, "contest_id", "SP-DX")), "identyfikator zawodów się liczy");
    assert_eq!(fields(&profile_differences(&a, &set(&next, "my_grid", "KN09AC"))), ["PROFILE_NAME", "MY_GRIDSQUARE"]);
}

#[test]
fn pola_pomijane_w_porownaniu() {
    let p = profile("Dom", "KN09AB");
    let slave = record("DL1ABC", "12:30:00", Some(&p));
    let mut master = slave.clone();
    let yes = Confirmation { rcvd: crate::model::QslRcvd::Yes, date: Some("20261222".into()) };
    master.qsl = crate::model::Confirmations { lotw: yes.clone(), eqsl: yes.clone(), card: yes };
    let sent = SentState { code: Some('Y'), date: Some("20261221".into()) };
    master.upload = crate::model::UploadStatus { lotw: sent.clone(), eqsl: sent.clone(), clublog: sent };
    master.qso.dxcc = DxccFields { dxcc: Some(230), cont: Some("EU".into()), cqz: Some(14), ituz: Some(28) };
    // „Karta obsłużona na masterze”.
    master.card_sent = CardSent { state: CardState::Sent, date: Some("20261223".into()), via: Some(CardVia::Bureau), manager: Some("SP9ZZ".into()) };
    let mut slave = slave;
    slave.adif_extra = Some("<LOTW_QSL_SENT:1>X <QSL_RCVD:1>? <QSL_SENT:1>X <QSLSDATE:3>abc <QSL_SENT_VIA:1>M".into());
    assert_eq!(compare(&log(&[&p], &[&master]), &log(&[&p], &[&slave])), []);

    // Lokator uzupełniony na masterze z potwierdzenia LoTW to niezgodność.
    master.qso.grid = Some("JO90".into());
    let d = compare(&log(&[&p], &[&master]), &log(&[&p], &[&slave]));
    assert_eq!(d, [FieldDiff { field: "GRIDSQUARE".into(), master: Some("JO90".into()), slave: None }]);
}

/// Każde porównywane pole osobno daje dokładnie jedną różnicę.
#[test]
fn roznica_kazdego_pola() {
    type Change = fn(&mut QsoRecord);
    let changes: &[(&str, Change)] = &[
        ("CALL", |r| r.qso.call = "DL2ABC".into()),
        ("TIME_ON", |r| r.qso_time = "2026-12-20T12:31:00Z".into()),
        ("FREQ", |r| r.qso.freq_hz = Some(14_026_000)),
        ("BAND", |r| r.qso.band = None),
        ("MODE", |r| r.qso.mode = "RTTY".into()),
        ("RST_SENT", |r| r.qso.rst_sent = Some("579".into())),
        ("RST_RCVD", |r| r.qso.rst_rcvd = Some("57".into())),
        ("STX_STRING", |r| r.qso.stx_string = Some("15".into())),
        ("SRX_STRING", |r| r.qso.srx_string = Some("14".into())),
        ("STX", |r| r.qso.stx = Some(1)),
        ("SRX", |r| r.qso.srx = Some(2)),
        ("STATE", |r| r.qso.state = Some("CT".into())),
        ("CNTY", |r| r.qso.cnty = Some("CT,HARTFORD".into())),
        ("GRIDSQUARE", |r| r.qso.grid = Some("JO80".into())),
        ("NAME", |r| r.qso.name = Some("Hans".into())),
        ("QTH", |r| r.qso.qth = Some("Berlin".into())),
        ("COMMENT", |r| r.qso.comment = Some("tnx".into())),
        ("SFI", |r| r.qso.solar.sfi = Some(145)),
        ("K_INDEX", |r| r.qso.solar.k_index = Some(3)),
        ("A_INDEX", |r| r.qso.solar.a_index = Some(12)),
        ("PROP_MODE", |r| r.qso.prop.prop_mode = Some("SAT".into())),
        ("SAT_NAME", |r| r.qso.prop.sat_name = Some("RS-44".into())),
        ("BAND_RX", |r| r.qso.prop.band_rx = Some("2M".into())),
        ("FREQ_RX", |r| r.qso.prop.freq_rx = Some(145_950_000)),
        ("VUCC_GRIDS", |r| r.qso.prop.vucc_grids = Some("JO90,JO91".into())),
        ("SOTA_REF", |r| r.qso.refs.sota_ref = Some("SP/BZ-001".into())),
        ("POTA_REF", |r| r.qso.refs.pota_ref = Some("PL-0001".into())),
        ("WWFF_REF", |r| r.qso.refs.wwff_ref = Some("SPFF-0001".into())),
        ("IOTA", |r| r.qso.refs.iota = Some("EU-132".into())),
        ("OPERATOR", |r| r.operator = None),
        ("NOTES", |r| r.adif_extra = Some("<NOTES:4>abcd".into())),
        ("TX_PWR", |r| r.qso.tx_pwr = Some(5.0)),
        ("MY_GRIDSQUARE", |r| r.qso.overrides.set("my_grid", "KN09AC").unwrap()),
    ];
    let p = profile("Dom", "KN09AB");
    let master = record("DL1ABC", "12:30:00", Some(&p));
    for f in contact_fields(&master) {
        assert!(changes.iter().any(|(name, _)| *name == f.0), "brak testu pola {}", f.0);
    }
    for (name, change) in changes {
        let mut slave = master.clone();
        change(&mut slave);
        assert_eq!(fields(&compare(&log(&[&p], &[&master]), &log(&[&p], &[&slave]))), [*name]);
    }
}

#[test]
fn nadpisanie_rowne_profilowi_nie_jest_roznica() {
    let p = profile("Dom", "KN09AB");
    let master = record("DL1ABC", "12:30:00", Some(&p));
    let mut slave = master.clone();
    slave.qso.overrides.set("my_grid", "KN09AB").unwrap();
    assert_eq!(compare(&log(&[&p], &[&master]), &log(&[&p], &[&slave])), []);
}

#[test]
fn qso_przepiete_na_masterze() {
    let a = profile("SP DX 2025", "KN09AB");
    let b = profile("SP DX 2026", "KN09AB");
    let slave = record("DL1ABC", "12:30:00", Some(&a));
    let master = QsoRecord { profile_id: Some(b.id), ..slave.clone() };
    let d = compare(&log(&[&a, &b], &[&master]), &log(&[&a], &[&slave]));
    assert_eq!(d, [FieldDiff { field: "PROFILE".into(), master: Some("SP DX 2026".into()), slave: Some("SP DX 2025".into()) }]);

    // Taka sama nazwa: różnicę pokazują identyfikatory.
    let twin = QsoProfile { id: new_id(), ..a.clone() };
    let master = QsoRecord { profile_id: Some(twin.id), ..slave.clone() };
    let d = compare(&log(&[&a, &twin], &[&master]), &log(&[&a], &[&slave]));
    assert_eq!(fields(&d), ["PROFILE"]);
    assert_ne!(d[0].master, d[0].slave);
}

/// Profil zmieniony na slave w polu, które QSO nadpisuje: różnicę widać w polach profilu.
#[test]
fn zmieniony_profil_z_nadpisaniem_w_qso() {
    let p = profile("Dom", "KN09AB");
    let mut r = record("DL1ABC", "12:30:00", Some(&p));
    r.qso.overrides.set("my_grid", "JO90").unwrap();
    let d = compare(&log(&[&p], &[&r]), &log(&[&set(&p, "my_grid", "KN09AC")], &[&r]));
    assert_eq!(fields(&d), ["PROFILE.MY_GRIDSQUARE"]);
}

#[test]
fn profil_z_mastera_wraca_z_qso() {
    let p = profile("SOTA", "KN09AB");
    let unlocked = QsoProfile { locked: true, ..p.clone() };
    let r = record("DL1ABC", "12:30:00", Some(&p));
    let plan = plan(&log(&[&p], &[]), &log(&[&unlocked], &[&r])).unwrap();
    assert_eq!((plan.report.new, plan.report.profiles_created), (1, 0));
    assert_eq!(plan.qsos, [r]);
    assert!(plan.questions.is_empty());
}

/// Taki sam profil pól stacji, ale inny rok w nazwie i inny identyfikator: nowy profil bez pytania.
#[test]
fn kolejna_edycja_zawodow() {
    let old = profile("SP DX 2025", "KN09AB");
    let new = QsoProfile { id: new_id(), name: "SP DX 2026".into(), ..old.clone() };
    let r = record("DL1ABC", "12:30:00", Some(&new));
    let plan = plan(&log(&[&old], &[]), &log(&[&new], &[&r])).unwrap();
    assert!(plan.questions.is_empty());
    assert_eq!(plan.profiles, std::slice::from_ref(&new));
    assert_eq!(plan.qsos[0].profile_id, Some(new.id));
}

#[test]
fn zmieniony_profil_wymaga_kopii_a_potem_jej_uzywa() {
    let p = profile("SOTA", "KN09AB");
    let changed = QsoProfile { locked: true, ..set(&p, "my_grid", "KN09AC") };
    let unused = profile("Nieużywany", "JO90");
    let r = record("DL1ABC", "12:30:00", Some(&p));
    let slave = log(&[&changed, &unused], &[&r]);
    let first = plan(&log(&[&p], &[]), &slave).unwrap();
    assert_eq!(first.questions, [ProfileQuestion { kind: QuestionKind::Copy, master: p.clone(), slave: changed.clone() }]);
    let [copy] = first.profiles.as_slice() else { panic!("{:?}", first.profiles) };
    assert_ne!(copy.id, p.id);
    assert_eq!((copy.name.as_str(), copy.locked, &copy.station), ("SOTA", true, &changed.station));
    assert_eq!(first.qsos[0].profile_id, Some(copy.id));

    let next = record("DL2ABC", "13:30:00", Some(&p));
    let slave = log(&[&changed], &[&r, &next]);
    let second = plan(&log(&[&p, copy], &[&first.qsos[0]]), &slave).unwrap();
    assert!(second.questions.is_empty() && second.profiles.is_empty());
    assert_eq!((second.report.new, second.report.already_imported), (1, 1));
    assert_eq!(second.qsos[0].profile_id, Some(copy.id));
}

#[test]
fn profil_poprawiony_po_imporcie_bez_nowych_qso() {
    let p = profile("SOTA", "KN09AB");
    let qsos: Vec<_> = (0..30).map(|i| record("DL1ABC", &format!("{:02}:{:02}:00", i / 6, i % 6 * 10), Some(&p))).collect();
    let qsos: Vec<_> = qsos.iter().collect();
    let plan = plan(&log(&[&p], &qsos), &log(&[&set(&p, "my_grid", "KN09AC")], &qsos)).unwrap();
    assert!(plan.questions.is_empty() && plan.profiles.is_empty() && plan.qsos.is_empty());
    assert_eq!(plan.report.mismatched.len(), 30);
    assert_eq!(
        plan.report.mismatched[0].differences,
        [FieldDiff { field: "MY_GRIDSQUARE".into(), master: Some("KN09AB".into()), slave: Some("KN09AC".into()) }]
    );
}

#[test]
fn duplikat_profilu_wymaga_zgody() {
    let there = profile("SOTA", "KN09AB");
    let here = QsoProfile { id: new_id(), ..there.clone() };
    let r = record("DL1ABC", "12:30:00", Some(&here));
    let plan = plan(&log(&[&there], &[]), &log(&[&here], &[&r])).unwrap();
    assert_eq!(plan.questions, [ProfileQuestion { kind: QuestionKind::Duplicate, master: there, slave: here.clone() }]);
    assert_eq!(plan.profiles, [here]);
}

#[test]
fn podwojnie_zalogowane_do_5_minut() {
    let there = record("DL1ABC", "12:30:00", None);
    let check = |time: &str, change: fn(&mut QsoRecord)| {
        let mut r = record("DL1ABC", time, None);
        change(&mut r);
        plan(&log(&[], &[&there]), &log(&[], &[&r])).unwrap().report
    };
    let r = check("12:35:00", |_| {});
    assert_eq!((r.new, r.double_logged.len()), (0, 1), "300 s");
    assert_eq!(r.double_logged[0].master_id, there.id);
    assert_eq!(check("12:25:00", |_| {}).double_logged.len(), 1, "300 s wcześniej");
    assert_eq!(check("12:35:01", |_| {}).new, 1, "301 s");
    assert_eq!(check("12:30:00", |r| r.qso.mode = "SSB".into()).new, 1, "inna emisja");
    assert_eq!(check("12:30:00", |r| (r.qso.band, r.qso.freq_hz) = (Some("40M".into()), Some(7_025_000))).new, 1, "inne pasmo");
    // Pasmo z częstotliwości i inny raport nie przeszkadzają.
    let r = check("12:31:00", |r| (r.qso.band, r.qso.rst_rcvd) = (None, Some("33".into())));
    assert_eq!(r.double_logged.len(), 1);
}

/// QSO ze slave nie wykluczają się nawzajem, także gdy jedno jest już na masterze.
#[test]
fn dwa_bliskie_qso_na_slave() {
    let a = record("DL1ABC", "12:30:00", None);
    let b = record("DL1ABC", "12:33:00", None);
    assert_eq!(plan(&log(&[], &[]), &log(&[], &[&a, &b])).unwrap().report.new, 2);
    let plan = plan(&log(&[], &[&a]), &log(&[], &[&a, &b])).unwrap();
    assert_eq!((plan.report.already_imported, plan.report.new), (1, 1));
    assert_eq!(plan.qsos, [b]);
}

#[test]
fn niespojne_dane_slave() {
    let p = profile("Dom", "KN09AB");
    let r = record("DL1ABC", "12:30:00", Some(&p));
    let changed = |change: fn(&mut QsoRecord)| {
        let mut r = r.clone();
        change(&mut r);
        log(&[&p], &[&r])
    };
    let cases = [
        ("QSO bez profilu w danych", log(&[], &[&r])),
        ("powtórzone QSO", log(&[&p], &[&r, &r])),
        ("powtórzony profil", log(&[&p, &p], &[&r])),
        ("profil bez nazwy", log(&[&QsoProfile { name: " ".into(), ..p.clone() }], &[])),
        ("profil bez znaku", log(&[&QsoProfile { station: StationValues::new(), ..p.clone() }], &[])),
        ("czas", changed(|r| r.qso_time = "2026-12-20 12:30".into())),
        ("znak małymi literami", changed(|r| r.qso.call = "dl1abc".into())),
        ("bez pasma i częstotliwości", changed(|r| (r.qso.band, r.qso.freq_hz) = (None, None))),
        ("data potwierdzenia", changed(|r| r.qsl.lotw = Confirmation { rcvd: crate::model::QslRcvd::Yes, date: Some("2026".into()) })),
        ("stan wysłania", changed(|r| r.upload.lotw.code = Some('X'))),
    ];
    for (what, slave) in cases {
        let e = plan(&LogSnapshot::default(), &slave).unwrap_err();
        assert!(matches!(e, Error::SyncInvalidData(_)), "{what}: {e}");
    }
}

#[test]
fn zgoda_tylko_na_te_same_pytania() {
    let p = profile("SOTA", "KN09AB");
    let q = ProfileQuestion { kind: QuestionKind::Copy, slave: set(&p, "my_grid", "KN09AC"), master: p.clone() };
    let locked = ProfileQuestion { master: QsoProfile { locked: true, ..p.clone() }, ..q.clone() };
    let other = ProfileQuestion { slave: set(&p, "my_grid", "KN09AD"), ..q.clone() };
    let questions = std::slice::from_ref(&q);
    assert!(is_approved(&[], &[]) && is_approved(questions, questions) && is_approved(questions, &[locked]));
    assert!(!is_approved(questions, &[]) && !is_approved(questions, std::slice::from_ref(&other)) && !is_approved(questions, &[q.clone(), other]));
}

#[test]
fn wpisy_dziennika_importu() {
    let report = SyncReport {
        new: 47,
        already_imported: 12,
        double_logged: vec![],
        mismatched: vec![Mismatch {
            id: new_id(),
            call: "DL1ABC".into(),
            qso_time: "2026-12-20T12:30:00Z".into(),
            differences: vec![FieldDiff { field: "RST_RCVD".into(), master: Some("59".into()), slave: Some("57".into()) }],
            record: vec![],
        }],
        profiles_created: 1,
    };
    let entries = SyncOutcome::Done(report).journal();
    let expected = [
        (JournalLevel::Warn, "Log sync: DL1ABC 2026-12-20 12:30 UTC differs: RST_RCVD master 59, slave 57"),
        (JournalLevel::Info, "Log sync: import completed: new=47, already_imported=12, double_logged=0, mismatched=1, profiles_created=1"),
    ];
    assert_eq!(entries.iter().map(|e| (e.level, e.text.as_str())).collect::<Vec<_>>(), expected);

    let e = plan(&LogSnapshot::default(), &log(&[], &[&record("DL1ABC", "12:30:00", Some(&profile("Dom", "KN09AB")))])).unwrap_err();
    let failed = import_failed(&e);
    assert_eq!(failed.level, JournalLevel::Error);
    assert!(failed.text.starts_with("Log sync: import failed: invalid sync data: QSO DL1ABC 2026-12-20T12:30:00Z: unknown profile "), "{}", failed.text);
}

#[test]
fn wpisy_dziennika_profili_i_pytan() {
    let one = |e: Vec<JournalEntry>| {
        let [e] = <[JournalEntry; 1]>::try_from(e).unwrap();
        (e.level, e.text)
    };
    assert_eq!(
        one(ProfilesOutcome::Done { created: 2, already_present: 1 }.journal()),
        (JournalLevel::Info, "Log sync: profiles received: created=2, already_present=1".into())
    );
    let master = profile("SOTA SP/BZ-001", "KN09AC");
    let e = plan_profiles(&[set(&master, "my_grid", "KN09AB")], std::slice::from_ref(&master)).unwrap_err();
    let failed = profiles_failed(&e);
    assert_eq!(failed.level, JournalLevel::Error);
    assert_eq!(failed.text, "Log sync: profiles rejected: \"SOTA SP/BZ-001\" differs: MY_GRIDSQUARE master KN09AC, slave KN09AB");

    let q = vec![ProfileQuestion { kind: QuestionKind::Copy, slave: set(&master, "my_grid", "KN09AB"), master }];
    assert_eq!(
        one(SyncOutcome::NeedsApproval(q.clone()).journal()),
        (JournalLevel::Debug, "Log sync: import waiting for approval: copies=1, duplicates=0".into())
    );
    assert_eq!(one(ProfilesOutcome::NeedsApproval(q).journal()).0, JournalLevel::Debug);
}
