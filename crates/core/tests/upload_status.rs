//! Stany wysłania QSO do LoTW, eQSL i Club Log (add-online-services, grupa 1).

mod common;
use common::*;
use oxilog_core::model::{QsoRecord, SentState, UploadStatus};

fn sent(code: Option<char>, date: Option<&str>) -> SentState {
    SentState { code, date: date.map(str::to_owned) }
}

/// 1.2: nowe QSO (New QSO) ma wszystkie stany „do wysłania”.
#[tokio::test]
async fn nowe_qso_do_wyslania() {
    let mut lb = logbook().await;
    let p = profile(&lb, "Dom", &[("station_call", "SP9ABC")]).await;
    lb.set_active_profile(p.id).await.unwrap();
    let q = save(&lb, "DL1ABC").await;
    assert_eq!(q.upload, UploadStatus::default());
}

/// 1.2: zapis i odczyt QSO z każdą literą stanu każdego serwisu.
#[tokio::test]
async fn zapis_i_odczyt_kazdego_stanu() {
    let lb = logbook().await;
    let p = profile(&lb, "Dom", &[("station_call", "SP9ABC")]).await;
    let mut records = Vec::new();
    let mut expected = Vec::new();
    let codes = [None, Some('Y'), Some('N'), Some('R'), Some('Q'), Some('I'), Some('M')];
    for (i, code) in codes.into_iter().enumerate() {
        let date = code.map(|_| format!("202612{:02}", i + 1));
        let upload = UploadStatus {
            lotw: sent(code.filter(|c| *c != 'M'), date.as_deref()),
            eqsl: sent(code.filter(|c| *c != 'M'), None),
            clublog: sent(code.filter(|c| matches!(c, 'Y' | 'N' | 'M')), date.as_deref()),
        };
        let id = uuid::Uuid::now_v7();
        records.push(QsoRecord {
            id,
            profile_id: Some(p.id),
            qso_time: format!("2026-12-01T10:{i:02}:00Z"),
            operator: None,
            qso: qso("DL1ABC"),
            qsl: Default::default(),
            upload: upload.clone(),
            card_sent: Default::default(),
            adif_extra: None,
        });
        // N w LoTW i eQSL to „do wysłania” (constrain-adif-columns D4).
        let mut read = upload;
        read.lotw.code = read.lotw.code.filter(|c| *c != 'N');
        read.eqsl.code = read.eqsl.code.filter(|c| *c != 'N');
        expected.push((id, read));
    }
    lb.import_qsos(records, None).await.unwrap();
    for (id, upload) in expected {
        assert_eq!(lb.qso(id).await.unwrap().upload, upload);
    }
}

/// 1.2: QSO z WSJT-X (`LoggedADIF`) ma wszystkie stany „do wysłania”, nawet gdy rekord
/// ma pola stanu wysłania.
#[tokio::test]
async fn qso_z_wsjtx_do_wyslania() {
    let lb = logbook().await;
    let rec = "<CALL:6>DL1ABC<QSO_DATE:8>20261201<TIME_ON:6>101500<BAND:3>20m<MODE:3>FT8\
               <LOTW_QSL_SENT:1>Y<LOTW_QSLSDATE:8>20261201<CLUBLOG_QSO_UPLOAD_STATUS:1>Y<EOR>";
    let q = lb.save_logged_adif(rec, None, None).await.unwrap().unwrap().qso;
    assert_eq!(q.upload, UploadStatus::default());
}

// ---- Edycja stanów (1.3, 1.4) i ADIF (2.1, 2.2) ----

use oxilog_core::adif::{Adif, get, parse};
use oxilog_core::model::{SentChange, SentView, UploadService};
use oxilog_core::{Logbook, Qso, QsoProfile};

async fn z_profilem() -> (Logbook, QsoProfile) {
    let mut lb = logbook().await;
    let p = profile(&lb, "Dom", &[("station_call", "SP9ABC")]).await;
    lb.set_active_profile(p.id).await.unwrap();
    (lb, p)
}

async fn import(lb: &Logbook, p: &QsoProfile, record: &str) -> (Qso, oxilog_core::adif::ImportSummary) {
    let text = format!("<CALL:6>DL1ABC<QSO_DATE:8>20261201<TIME_ON:4>1234<BAND:3>20m<MODE:2>CW{record}<EOR>\n");
    let summary = lb.import_adif(&parse(text.as_bytes()).unwrap(), oxilog_core::ImportProfile::Profile(p.id), None).await.unwrap();
    let q = lb.qsos().await.unwrap().pop().unwrap();
    (q, summary)
}

async fn export(lb: &Logbook) -> Adif {
    let mut out = Vec::new();
    lb.export_adif(None, &mut out, None).await.unwrap();
    parse(&out).unwrap()
}

fn change(view: SentView, date: Option<&str>) -> Option<SentChange> {
    Some(SentChange { view, date: date.map(str::to_owned) })
}

/// qsl-confirmations „Wyłączenie QSO z wysyłki”: tylko LoTW się zmienia.
#[tokio::test]
async fn wylaczenie_qso_z_wysylki() {
    let (lb, p) = z_profilem().await;
    let (q, _) = import(&lb, &p, "<EQSL_QSL_SENT:1>Y<EQSL_QSLSDATE:8>20261202<CLUBLOG_QSO_UPLOAD_STATUS:1>Y").await;
    let mut e = q.to_edit();
    e.upload.lotw = change(SentView::Excluded, None);
    let r = lb.edit_qso_checked(q.id, e).await.unwrap();
    assert_eq!(r.qso.upload.lotw, sent(Some('I'), None));
    assert_eq!(r.qso.upload.lotw.view(UploadService::Lotw), SentView::Excluded);
    assert_eq!((r.qso.upload.eqsl, r.qso.upload.clublog), (q.upload.eqsl, q.upload.clublog), "inne stany bez zmian");
    assert!(!r.clublog_modified);
}

/// qsl-confirmations „Ręczne oznaczenie wysłania”: „wysłane” bez daty dostaje dzisiejszą datę UTC.
#[tokio::test]
async fn reczne_oznaczenie_wyslania() {
    let (lb, _) = z_profilem().await;
    let q = save(&lb, "DL1ABC").await;
    let mut e = q.to_edit();
    e.upload.eqsl = change(SentView::Sent, None);
    let q = lb.edit_qso(q.id, e).await.unwrap();
    assert_eq!(q.upload.eqsl, sent(Some('Y'), Some(&oxilog_core::time::today_adif())));
    let mut e = q.to_edit();
    e.upload.clublog = change(SentView::Sent, Some("20261205"));
    e.upload.eqsl = change(SentView::Pending, None);
    let q = lb.edit_qso(q.id, e).await.unwrap();
    assert_eq!(q.upload.clublog, sent(Some('Y'), Some("20261205")));
    assert_eq!(q.upload.eqsl, SentState::default(), "„do wysłania” to brak pola");
    let mut e = q.to_edit();
    e.upload.lotw = change(SentView::Sent, Some("2026-12-05"));
    assert!(matches!(lb.edit_qso(q.id, e).await.unwrap_err(), oxilog_core::Error::Validation { field: "lotw_qslsdate", .. }));
}

/// D7: ustawienie stanu usuwa z pól dodatkowych niepoprawną wartość tego pola; eksport ma
/// jedno `LOTW_QSL_SENT`, a inne pola dodatkowe zostają.
#[tokio::test]
async fn ustawienie_stanu_usuwa_niepoprawna_wartosc() {
    let (lb, p) = z_profilem().await;
    let (q, summary) = import(&lb, &p, "<LOTW_QSL_SENT:1>X<NOTES:4>Hans<EQSL_QSL_SENT:1>Z").await;
    assert_eq!(summary.extra_fields.get("LOTW_QSL_SENT"), Some(&1));
    let mut e = q.to_edit();
    e.upload.lotw = change(SentView::Excluded, None);
    lb.edit_qso(q.id, e).await.unwrap();
    let names: Vec<_> = lb.adif_extra(q.id).await.unwrap().into_iter().map(|f| format!("{}={}", f.name, f.value)).collect();
    assert_eq!(names, ["NOTES=Hans", "EQSL_QSL_SENT=Z"]);
    let out = export(&lb).await;
    let rec = &out.records[0];
    assert_eq!(rec.iter().filter(|f| f.name == "LOTW_QSL_SENT").count(), 1);
    assert_eq!(get(rec, "LOTW_QSL_SENT"), Some("I"));
    assert_eq!(get(rec, "NOTES"), Some("Hans"));
    assert_eq!(get(rec, "EQSL_QSL_SENT"), Some("Z"));
}

/// qsl-confirmations „Poprawka raportu po wysłaniu”: Club Log `M`, LoTW bez zmian.
#[tokio::test]
async fn poprawka_raportu_po_wyslaniu() {
    let (lb, p) = z_profilem().await;
    let (q, _) = import(&lb, &p, "<RST_RCVD:3>579<LOTW_QSL_SENT:1>Y<CLUBLOG_QSO_UPLOAD_STATUS:1>Y<CLUBLOG_QSO_UPLOAD_DATE:8>20261201").await;
    let r = lb.edit_qso_checked(q.id, oxilog_core::QsoEdit { rst_rcvd: Some("559".into()), ..q.to_edit() }).await.unwrap();
    assert!(r.clublog_modified);
    assert_eq!(r.qso.upload.clublog, sent(Some('M'), Some("20261201")));
    assert_eq!(r.qso.upload.clublog.view(UploadService::ClubLog), SentView::Modified);
    assert_eq!(r.qso.upload.lotw, q.upload.lotw);
    // Kolejna poprawka: już `M`, bez ponownego znacznika.
    let r = lb.edit_qso_checked(q.id, oxilog_core::QsoEdit { band: Some("40M".into()), ..r.qso.to_edit() }).await.unwrap();
    assert!(!r.clublog_modified);
    assert_eq!(r.qso.upload.clublog.code, Some('M'));
}

/// add-sota-csv-export: Club Log nie dostaje komentarza, więc jego zmiana nie daje `M`.
#[tokio::test]
async fn komentarz_po_wyslaniu_bez_m() {
    let (lb, p) = z_profilem().await;
    let (q, _) = import(&lb, &p, "<CLUBLOG_QSO_UPLOAD_STATUS:1>Y<CLUBLOG_QSO_UPLOAD_DATE:8>20261201").await;
    let r = lb.edit_qso_checked(q.id, oxilog_core::QsoEdit { comment: Some("tnx".into()), ..q.to_edit() }).await.unwrap();
    assert!(!r.clublog_modified);
    assert_eq!(r.qso.upload.clublog.code, Some('Y'));
    assert_eq!(r.qso.comment.as_deref(), Some("tnx"));
    // Tak samo moc (trim-station-fields, „Zmiana mocy po wysłaniu”).
    let r = lb.edit_qso_checked(q.id, oxilog_core::QsoEdit { tx_pwr: Some(50.0), ..r.qso.to_edit() }).await.unwrap();
    assert!(!r.clublog_modified);
    assert_eq!((r.qso.upload.clublog.code, r.qso.tx_pwr), (Some('Y'), Some(50.0)));
}

/// qsl-confirmations „Zmiana tylko potwierdzenia”, stan `N` i ręczny wybór stanu Club Log.
#[tokio::test]
async fn zmiana_tylko_potwierdzenia_i_inne_stany() {
    let (lb, p) = z_profilem().await;
    let (q, _) = import(&lb, &p, "<CLUBLOG_QSO_UPLOAD_STATUS:1>Y").await;
    let mut e = q.to_edit();
    e.qsl.card.rcvd = oxilog_core::model::QslRcvd::Yes;
    let r = lb.edit_qso_checked(q.id, e).await.unwrap();
    assert!(!r.clublog_modified);
    assert_eq!(r.qso.upload.clublog.code, Some('Y'));
    // Ręczny wybór stanu Club Log w tej samej edycji wygrywa.
    let mut e = QsoEdit { call: "DL2ABC".into(), ..r.qso.to_edit() };
    e.upload.clublog = change(SentView::Sent, Some("20261210"));
    let r = lb.edit_qso_checked(q.id, e).await.unwrap();
    assert!(!r.clublog_modified);
    assert_eq!(r.qso.upload.clublog, sent(Some('Y'), Some("20261210")));

    let (q, _) = import(&lb, &p, "<RST_SENT:3>599<CLUBLOG_QSO_UPLOAD_STATUS:1>N<LOTW_QSL_SENT:1>Y<EQSL_QSL_SENT:1>Y").await;
    let r = lb.edit_qso_checked(q.id, QsoEdit { rst_sent: Some("589".into()), ..q.to_edit() }).await.unwrap();
    assert!(!r.clublog_modified);
    assert_eq!(r.qso.upload, q.upload, "N w Club Log i Y w LoTW i eQSL bez zmian");
}

use oxilog_core::QsoEdit;

/// adif-exchange „Stan wysłania z pliku”.
#[tokio::test]
async fn stan_wyslania_z_pliku() {
    let (lb, p) = z_profilem().await;
    let (q, s) = import(&lb, &p, "<LOTW_QSL_SENT:1>Y<LOTW_QSLSDATE:8>20261201<CLUBLOG_QSO_UPLOAD_STATUS:1>N").await;
    assert_eq!(q.upload.lotw, sent(Some('Y'), Some("20261201")));
    assert_eq!(q.upload.lotw.view(UploadService::Lotw), SentView::Sent);
    assert_eq!(q.upload.clublog.view(UploadService::ClubLog), SentView::Excluded);
    assert_eq!(q.upload.eqsl.view(UploadService::Eqsl), SentView::Pending);
    assert!(s.extra_fields.is_empty(), "{:?}", s.extra_fields);
}

/// adif-exchange „Oczekujące wysłanie w pliku” i „Niepoprawny stan wysłania”.
#[tokio::test]
async fn oczekujace_i_niepoprawne_stany() {
    let (lb, p) = z_profilem().await;
    let (q, s) = import(&lb, &p, "<EQSL_QSL_SENT:1>r").await;
    assert_eq!(q.upload.eqsl.code, Some('R'));
    assert_eq!(q.upload.eqsl.view(UploadService::Eqsl), SentView::Pending);
    assert!(s.extra_fields.is_empty());
    let (lb, p) = z_profilem().await;
    let (q, s) = import(&lb, &p, "<LOTW_QSL_SENT:1>X<CLUBLOG_QSO_UPLOAD_STATUS:1>I<EQSL_QSLSDATE:8>2026120X").await;
    assert_eq!(q.upload, UploadStatus::default());
    let extra: Vec<_> = s.extra_fields.keys().map(String::as_str).collect();
    assert_eq!(extra, ["CLUBLOG_QSO_UPLOAD_STATUS", "EQSL_QSLSDATE", "LOTW_QSL_SENT"]);
    let fields: Vec<_> = lb.adif_extra(q.id).await.unwrap().into_iter().map(|f| (f.name, f.value)).collect();
    assert!(fields.contains(&("LOTW_QSL_SENT".into(), "X".into())));
}

/// adif-exchange „Eksport wysłanego QSO” i „Zachowanie wartości z pliku”.
#[tokio::test]
async fn eksport_stanow_wyslania() {
    let (lb, _) = z_profilem().await;
    let q = save(&lb, "DL1ABC").await;
    let mut e = q.to_edit();
    e.upload.lotw = change(SentView::Sent, Some("20261201"));
    lb.edit_qso(q.id, e).await.unwrap();
    let out = export(&lb).await;
    let rec = &out.records[0];
    assert_eq!(get(rec, "LOTW_QSL_SENT"), Some("Y"));
    assert_eq!(get(rec, "LOTW_QSLSDATE"), Some("20261201"));
    for absent in ["CLUBLOG_QSO_UPLOAD_STATUS", "CLUBLOG_QSO_UPLOAD_DATE", "EQSL_QSL_SENT", "EQSL_QSLSDATE"] {
        assert_eq!(get(rec, absent), None, "{absent}");
    }

    let (lb, p) = z_profilem().await;
    import(&lb, &p, "<LOTW_QSL_SENT:1>Q").await;
    assert_eq!(get(&export(&lb).await.records[0], "LOTW_QSL_SENT"), Some("Q"));
}

/// 2.2: import i eksport rekordu z wszystkimi sześcioma polami bez zmian wartości.
#[tokio::test]
async fn szesc_pol_bez_zmian_w_obie_strony() {
    let (lb, p) = z_profilem().await;
    let fields = [
        ("LOTW_QSL_SENT", "R"),
        ("LOTW_QSLSDATE", "20261101"),
        ("EQSL_QSL_SENT", "I"),
        ("EQSL_QSLSDATE", "20261102"),
        ("CLUBLOG_QSO_UPLOAD_STATUS", "M"),
        ("CLUBLOG_QSO_UPLOAD_DATE", "20261103"),
    ];
    let record: String = fields.iter().map(|(n, v)| format!("<{n}:{}>{v}", v.len())).collect();
    let (_, s) = import(&lb, &p, &record).await;
    assert!(s.extra_fields.is_empty());
    let out = export(&lb).await;
    for (n, v) in fields {
        assert_eq!(get(&out.records[0], n), Some(v), "{n}");
        assert_eq!(out.records[0].iter().filter(|f| f.name == n).count(), 1, "{n}");
    }
}

// ---- Wybór QSO do wysłania, zapis wyniku i pobieranie (7.1, 7.2) ----

use oxilog_core::qsl::QslSource;

/// QSO z podanym stanem wysłania do każdego serwisu, w profilu `p`.
async fn z_stanem(lb: &Logbook, p: &QsoProfile, call: &str, minute: u32, upload: UploadStatus) -> uuid::Uuid {
    z_innym_znakiem(lb, p, call, minute, upload, None).await
}

/// QSO ze stanem wysłania i, gdy podany, innym znakiem stacji jako wyjątkiem z importu.
async fn z_innym_znakiem(lb: &Logbook, p: &QsoProfile, call: &str, minute: u32, upload: UploadStatus, station: Option<&str>) -> uuid::Uuid {
    let id = uuid::Uuid::now_v7();
    let mut contact = qso(call);
    if let Some(station) = station {
        contact.overrides.set("station_call", station).unwrap();
    }
    lb.import_qsos(
        vec![QsoRecord {
            id,
            profile_id: Some(p.id),
            qso_time: format!("2026-12-01T10:{minute:02}:00Z"),
            operator: None,
            qso: contact,
            qsl: Default::default(),
            upload,
            card_sent: Default::default(),
            adif_extra: None,
        }],
        None,
    )
    .await
    .unwrap();
    id
}

fn ids(p: &oxilog_core::PendingUploads) -> Vec<uuid::Uuid> {
    p.qsos.iter().map(|q| q.id).collect()
}

/// Scenariusz „QSO z innym znakiem stacji”: wysyłka tylko QSO ze znakiem konta (bez
/// rozróżniania wielkości liter), pozostałe liczone jako pominięte.
#[tokio::test]
async fn qso_z_innym_znakiem_stacji() {
    let (lb, p) = z_profilem().await;
    let home = z_stanem(&lb, &p, "DL1ABC", 1, UploadStatus::default()).await;
    let portable = z_innym_znakiem(&lb, &p, "DL2ABC", 2, UploadStatus::default(), Some("SP9ABC/P")).await;
    let pending = lb.pending_uploads(UploadService::Eqsl, Some("sp9abc")).await.unwrap();
    assert_eq!((ids(&pending), pending.other_station), (vec![home], 1));
    let pending = lb.pending_uploads(UploadService::Eqsl, Some("SP9ABC/P")).await.unwrap();
    assert_eq!((ids(&pending), pending.other_station), (vec![portable], 1));
}

/// Scenariusz „QSO oznaczone »nie wysyłać«” i wybór `M` tylko dla Club Log: litery
/// „do wysłania” (brak, N, R, Q w LoTW i eQSL) są wybierane, Y i I nie są.
#[tokio::test]
async fn wybor_stanow_do_wyslania() {
    let (lb, p) = z_profilem().await;
    let mut expected: std::collections::BTreeMap<UploadService, Vec<uuid::Uuid>> = Default::default();
    let cases: [(Option<char>, Option<char>); 6] =
        [(None, None), (Some('Y'), Some('Y')), (Some('I'), Some('N')), (Some('N'), Some('M')), (Some('R'), None), (Some('Q'), Some('Y'))];
    for (i, (code, clublog)) in cases.into_iter().enumerate() {
        let upload = UploadStatus { lotw: sent(code, None), eqsl: sent(code, None), clublog: sent(clublog, None) };
        let id = z_stanem(&lb, &p, "DL1ABC", i as u32, upload).await;
        if !matches!(code, Some('Y' | 'I')) {
            expected.entry(UploadService::Lotw).or_default().push(id);
            expected.entry(UploadService::Eqsl).or_default().push(id);
        }
        if !matches!(clublog, Some('Y' | 'N')) {
            expected.entry(UploadService::ClubLog).or_default().push(id);
        }
    }
    for service in UploadService::ALL {
        let pending = lb.pending_uploads(service, Some("SP9ABC")).await.unwrap();
        assert_eq!(ids(&pending), expected[&service], "{service:?}");
        assert_eq!(pending.other_station, 0);
    }
}

/// `mark_uploaded`: wszystkie podane QSO w jednej transakcji dostają „wysłane” z datą,
/// inne serwisy i QSO bez zmian, niepoprawne wartości pól tego serwisu znikają z pól
/// dodatkowych. Zła data nie zmienia niczego.
#[tokio::test]
async fn zapis_wyniku_wysylki() {
    let (lb, p) = z_profilem().await;
    let (a, _) = import(&lb, &p, "<EQSL_QSL_SENT:3>Bad<EQSL_QSLSDATE:3>zle<NOTES:4>Hans").await;
    let b = z_stanem(&lb, &p, "DL2ABC", 5, UploadStatus::default()).await;
    let c = z_stanem(&lb, &p, "DL3ABC", 6, UploadStatus::default()).await;
    assert!(lb.mark_uploaded(UploadService::Eqsl, &[a.id, b], "2026-12-20").await.is_err());
    assert_eq!(lb.qso(b).await.unwrap().upload, UploadStatus::default(), "zła data: bez zmian");
    assert_eq!(lb.mark_uploaded(UploadService::Eqsl, &[a.id, b, uuid::Uuid::now_v7()], "20261220").await.unwrap(), 2);
    for id in [a.id, b] {
        let q = lb.qso(id).await.unwrap();
        assert_eq!(q.upload.eqsl, sent(Some('Y'), Some("20261220")));
        assert_eq!((q.upload.lotw.code, q.upload.clublog.code), (None, None));
    }
    assert_eq!(lb.qso(c).await.unwrap().upload, UploadStatus::default());
    let extra: Vec<String> = lb.adif_extra(a.id).await.unwrap().into_iter().map(|f| f.name).collect();
    assert_eq!(extra, ["NOTES"]);
    assert!(lb.pending_uploads(UploadService::Eqsl, Some("SP9ABC")).await.unwrap().qsos.iter().all(|q| q.id == c));
}

/// Pobranie potwierdzeń z serwisu: te same zasady co import z pliku, data pobrania
/// w logu osobno dla serwisu; nieudane (nie ADIF) nie zmienia QSO ani daty.
#[tokio::test]
async fn pobranie_potwierdzen_z_data() {
    let (lb, p) = z_profilem().await;
    let id = z_stanem(&lb, &p, "DL1ABC", 34, UploadStatus::default()).await;
    assert_eq!(lb.last_download("eqsl").await.unwrap(), None);
    let adif = b"<CALL:6>DL1ABC<QSO_DATE:8>20261201<TIME_ON:4>1034<BAND:3>20m<MODE:2>CW<QSL_RCVD:1>Y<EOR>";
    let r = lb.import_downloaded_confirmations(QslSource::Eqsl, "eqsl", b"<EOH>", "20261210", None).await.unwrap();
    assert_eq!((r.records, r.confirmed), (0, 0));
    assert_eq!(lb.last_download("eqsl").await.unwrap().as_deref(), Some("20261210"));
    assert!(lb.import_downloaded_confirmations(QslSource::Eqsl, "eqsl", b"to nie ADIF", "20261215", None).await.is_err());
    assert_eq!(lb.last_download("eqsl").await.unwrap().as_deref(), Some("20261210"), "nieudane pobranie");
    let r = lb.import_downloaded_confirmations(QslSource::Eqsl, "eqsl", adif, "20261220", None).await.unwrap();
    assert_eq!((r.records, r.confirmed), (1, 1));
    assert_eq!(lb.qso(id).await.unwrap().qsl.eqsl.date.as_deref(), Some("20261220"));
    assert_eq!(lb.last_download("eqsl").await.unwrap().as_deref(), Some("20261220"));
    assert_eq!(lb.last_download("lotw").await.unwrap(), None, "osobno dla każdego serwisu");
}

// ---- Zmiana znaku stacji w Profilu QSO (add-clublog-upload 5.1, design D7) ----

use oxilog_core::Confirm;

/// Scenariusz „Nowy znak w profilu”: `M` dostaje tylko QSO wysłane do Club Log, które dziedziczy
/// znak z profilu; QSO z własnym znakiem, niewysłane i „nie wysyłać” bez zmian; data zostaje.
#[tokio::test]
async fn nowy_znak_w_profilu() {
    let (lb, p) = z_profilem().await;
    let clublog = |code: Option<char>, date: Option<&str>| UploadStatus { clublog: sent(code, date), ..Default::default() };
    let wyslane = z_stanem(&lb, &p, "DL1ABC", 1, clublog(Some('Y'), Some("20261202"))).await;
    let portable = z_innym_znakiem(&lb, &p, "DL2ABC", 2, clublog(Some('Y'), Some("20261202")), Some("SP9ABC/P")).await;
    let niewyslane = z_stanem(&lb, &p, "DL3ABC", 3, UploadStatus::default()).await;
    let nie_wysylac = z_stanem(&lb, &p, "DL4ABC", 4, clublog(Some('N'), None)).await;
    let mut st = p.station.clone();
    st.set("station_call", "SQ9ABC").unwrap();
    let r = lb.edit_profile(p.id, &p.name, st, Confirm::Yes { affected: 3 }).await.unwrap();
    assert_eq!((r.affected, r.clublog_modified, r.name.as_str()), (3, 1, p.name.as_str()));
    let state = |q: oxilog_core::Qso| (q.upload.clublog.code, q.upload.clublog.date);
    assert_eq!(state(lb.qso(wyslane).await.unwrap()), (Some('M'), Some("20261202".into())));
    assert_eq!(state(lb.qso(portable).await.unwrap()), (Some('Y'), Some("20261202".into())));
    assert_eq!(state(lb.qso(niewyslane).await.unwrap()), (None, None));
    assert_eq!(state(lb.qso(nie_wysylac).await.unwrap()).0, Some('N'));
}

/// Scenariusz „Zmiana lokatora w profilu”: inne pola stacji nie zmieniają stanu Club Log.
#[tokio::test]
async fn zmiana_lokatora_w_profilu() {
    let (lb, p) = z_profilem().await;
    let id = z_stanem(&lb, &p, "DL1ABC", 1, UploadStatus { clublog: sent(Some('Y'), Some("20261202")), ..Default::default() }).await;
    let mut st = p.station.clone();
    st.set("my_grid", "KN09ac").unwrap();
    let r = lb.edit_profile(p.id, &p.name, st, Confirm::Yes { affected: 1 }).await.unwrap();
    assert_eq!(r.clublog_modified, 0);
    assert_eq!(lb.qso(id).await.unwrap().upload.clublog.code, Some('Y'));
}

/// add-clublog-upload 2.4 (design D8): wybór bez znaku konta zwraca QSO wszystkich znaków
/// stacji, a QSO bez znaku stacji liczy osobno.
#[tokio::test]
async fn wybor_bez_znaku_konta() {
    let (lb, p) = z_profilem().await;
    let home = z_stanem(&lb, &p, "DL1ABC", 1, UploadStatus::default()).await;
    let portable = z_innym_znakiem(&lb, &p, "DL2ABC", 2, UploadStatus::default(), Some("SP9ABC/P")).await;
    let bez_znaku = uuid::Uuid::now_v7();
    lb.import_qsos(
        vec![QsoRecord {
            id: bez_znaku,
            profile_id: None,
            qso_time: "2026-12-01T10:03:00Z".into(),
            operator: None,
            qso: qso("DL3ABC"),
            qsl: Default::default(),
            upload: UploadStatus::default(),
            card_sent: Default::default(),
            adif_extra: None,
        }],
        None,
    )
    .await
    .unwrap();
    let pending = lb.pending_uploads(UploadService::ClubLog, None).await.unwrap();
    assert_eq!((ids(&pending), pending.other_station, pending.no_station), (vec![home, portable], 0, 1));
}

/// add-qso-edit-profile-picker 1.2: inny znak stacji po zmianie profilu daje w Club Log `M`,
/// ten sam znak i ręcznie ustawiony stan nie; LoTW i eQSL bez zmian.
#[tokio::test]
async fn zmiana_profilu_po_wyslaniu() {
    let (lb, home) = z_profilem().await;
    let same = profile(&lb, "Dom 2", &[("station_call", "sp9abc"), ("my_grid", "JO91")]).await;
    let portable = profile(&lb, "Teren", &[("station_call", "SP9ABC/P")]).await;
    let (q, _) = import(&lb, &home, "<LOTW_QSL_SENT:1>Y<EQSL_QSL_SENT:1>Y<CLUBLOG_QSO_UPLOAD_STATUS:1>Y<CLUBLOG_QSO_UPLOAD_DATE:8>20261201").await;

    let r = lb.edit_qso_checked(q.id, QsoEdit { profile_id: Some(same.id), ..q.to_edit() }).await.unwrap();
    assert!(!r.clublog_modified);
    assert_eq!(r.qso.upload, q.upload);

    let r = lb.edit_qso_checked(q.id, QsoEdit { profile_id: Some(portable.id), ..q.to_edit() }).await.unwrap();
    assert!(r.clublog_modified);
    assert_eq!(r.qso.upload.clublog, sent(Some('M'), Some("20261201")));
    assert_eq!((&r.qso.upload.lotw, &r.qso.upload.eqsl), (&q.upload.lotw, &q.upload.eqsl));

    let mut e = QsoEdit { profile_id: Some(home.id), ..q.to_edit() };
    e.upload.clublog = change(SentView::Sent, Some("20261210"));
    let r = lb.edit_qso_checked(q.id, e).await.unwrap();
    assert!(!r.clublog_modified);
    assert_eq!(r.qso.upload.clublog, sent(Some('Y'), Some("20261210")));
}
